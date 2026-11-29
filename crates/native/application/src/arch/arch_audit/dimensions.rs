//! The audit of dimensions, columns, view marks and levels (arch_audit.rs re-exports it).

use super::*;

// ── Dimensions, columns, view marks, levels ─────────────────────────────────────────────────────────────────────

pub(super) fn set_words(b: kentos_commands::DimensionSetBreak) -> &'static str {
    use kentos_commands::DimensionSetBreak as B;
    match b {
        B::HostGone => "Ölçü dizisinin duvarı çizimde yok; ölçüler son yerlerinde duruyor.",
        B::UnsupportedWall => {
            "Ölçü dizisinin duvar kenarı artık ölçülemiyor (pahlı köşe, yay ya da olmayan kenar); ölçüler son yerlerinde duruyor."
        }
        B::OpeningUnplaced => {
            "Ölçü dizisinin bir açıklığı duvarına yerleşmiyor; ölçüler son yerlerinde duruyor."
        }
        B::MixedSources => {
            "Ölçü dizisinin duvarları artık farklı katlarda; ölçüler son yerlerinde duruyor."
        }
    }
}

impl Audit<'_> {
    pub(super) fn dimensions(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        let mut members: HashSet<String> = HashSet::new();
        for set in self.doc.dimension_sets() {
            let ms: Vec<String> = set
                .members
                .iter()
                .map(|m| m.uid.to_string())
                .filter(|u| {
                    kentos_domain::Uuid::parse_str(u)
                        .ok()
                        .and_then(|u| self.doc.slot_of(u))
                        .is_some()
                })
                .collect();
            members.extend(ms.iter().cloned());
            let Some(b) = set.broken else { continue };
            let first = ms
                .first()
                .and_then(|u| kentos_domain::Uuid::parse_str(u).ok())
                .and_then(|u| self.doc.slot_of(u))
                .and_then(|s| self.doc.get(s));
            let at = match first {
                Some(Entity::Dimension(d)) => core(d.a),
                _ => core(set.at),
            };
            let fix = (!self.doc.layers().is_locked(&set.layer_id)).then(|| {
                fix(
                    "Diziyi bağımsız ölçülere ayır",
                    "cad.dimensionsets.edit",
                    json!({"id": set.id, "operation": {"kind": "detach"}}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Dimensions,
                codes::ARCH_DIMENSION_SET_BROKEN,
                set_words(b).into(),
                "Duvarı ya da açıklığı düzeltin; dizi kendiliğinden güncellenir.",
                ms,
                at,
                fix,
            ));
        }
        for e in self.doc.entities() {
            let Entity::Dimension(d) = e else { continue };
            let uid = self.uid_of(e);
            if members.contains(&uid) {
                continue;
            }
            let Some(refs) = d.refs.as_deref() else {
                continue;
            };
            let broken: Vec<&str> = [("a", &refs.a), ("b", &refs.b), ("c", &refs.c)]
                .into_iter()
                .filter(|(_, r)| r.as_ref().is_some_and(|r| r.broken.is_some()))
                .map(|(k, _)| k)
                .collect();
            if broken.is_empty() {
                continue;
            }
            let fix = (!self.locked(e)).then(|| {
                let points: Vec<serde_json::Value> = broken
                    .iter()
                    .map(|k| json!({"point": k, "to": null}))
                    .collect();
                fix(
                    // UR-025: freeing is no fix of the value: the label says the points stay and the value with them.
                    "Bağı çöz (noktalar eski yerinde, değer değişmez)",
                    "cad.dimensions.reassociate",
                    json!({"uid": uid, "points": points}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Dimensions,
                codes::ARCH_DIMENSION_BROKEN,
                format!(
                    "İlişkili ölçünün bağı koptu ({}); noktaları eski yerlerinde, değeri nesnenin bugünkü ölçüsü değil.",
                    broken.join(", ")
                ),
                "Yeniden bağla ile noktaları nesneye bağlayın, değer güncellenir; bağı çözmek değeri değiştirmez, ölçü kısmen bağlı kalır.",
                vec![uid],
                core(d.a),
                fix,
            ));
        }
        out
    }

    /// Grids sharing a label on one level (docs/adr/0725 §6): each one after the first said with the first; its fix
    /// deletes it when it lies on the first and no column stands on it, else gives it the next label no grid of the
    /// level has and no fix before gave.
    pub(super) fn grids(&self) -> Vec<ArchAuditFinding> {
        let grids: Vec<(&Entity, &kentos_commands::GridFields)> = self
            .doc
            .entities()
            .filter_map(|e| match e {
                Entity::Grid(g) => Some((e, &*g.grid)),
                _ => None,
            })
            .collect();
        let tied: HashSet<String> = self
            .doc
            .entities()
            .filter_map(|e| match e {
                Entity::Column(c) => c.column.grids.clone(),
                _ => None,
            })
            .flatten()
            .collect();
        let mut taken: HashSet<(Option<String>, String)> = grids
            .iter()
            .map(|(_, g)| (g.arch.level.clone(), g.label.clone()))
            .collect();
        let mut order: Vec<(Option<String>, String)> = Vec::new();
        let mut groups: BTreeMap<(Option<String>, String), Vec<usize>> = BTreeMap::new();
        for (i, (_, g)) in grids.iter().enumerate() {
            let key = (g.arch.level.clone(), g.label.clone());
            if !groups.contains_key(&key) {
                order.push(key.clone());
            }
            groups.entry(key).or_default().push(i);
        }
        let mut out = Vec::new();
        for key in order {
            let list = &groups[&key];
            let (first_e, first) = grids[list[0]];
            for &k in &list[1..] {
                let (e, g) = grids[k];
                let uid = self.uid_of(e);
                let fix = (!self.locked(e)).then(|| {
                    if lies_on(g, first) && !tied.contains(&uid) {
                        fix(
                            "Üst üste binen aksı sil",
                            "cad.entities.delete",
                            json!({"uids": [uid]}),
                        )
                    } else {
                        let mut label = kentos_commands::next_label(&g.label);
                        while taken.contains(&(key.0.clone(), label.clone())) {
                            label = kentos_commands::next_label(&label);
                        }
                        taken.insert((key.0.clone(), label.clone()));
                        fix(
                            format!("Aksı “{label}” olarak adlandır"),
                            "cad.arch.edit",
                            json!({"uids": [uid], "operation": {"kind": "set", "label": label}}),
                        )
                    }
                });
                out.push(finding(
                    ArchAuditCheck::Grids,
                    codes::ARCH_GRID_LABEL_DUPLICATE,
                    format!("“{}” etiketi bu katta birden çok aksta.", g.label),
                    "Akslardan birini yeniden adlandırın (Öznitelikler ya da Aksları numarala); üst üste binen fazla aksı silin.",
                    vec![self.uid_of(first_e), uid],
                    grid_middle(g),
                    fix,
                ));
            }
        }
        out
    }

    pub(super) fn columns(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::Column(c) = e else { continue };
            let Some(b) = c.column.broken else { continue };
            let (what, repair) = split(b.words());
            let fix = (!self.locked(e)).then(|| {
                fix(
                    "Kolonu akslardan ayır",
                    "cad.arch.edit",
                    json!({"uids": [self.uid_of(e)], "operation": {"kind": "detach"}}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Columns,
                codes::ARCH_COLUMN_GRID_GONE,
                what,
                repair,
                vec![self.uid_of(e)],
                core(c.column.at),
                fix,
            ));
        }
        out
    }

    pub(super) fn viewmarks(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::ViewMark(v) = e else { continue };
            let Some(b) = v.mark.broken else { continue };
            let (what, repair) = split(b.words());
            let message = if v.mark.mark.is_empty() {
                what
            } else {
                format!("“{}” işareti: {what}", v.mark.mark)
            };
            let fix = (!self.locked(e)).then(|| {
                fix(
                    "İşareti hedefinden ayır",
                    "cad.viewmarks.edit",
                    json!({"uids": [self.uid_of(e)], "operation": {"kind": "detach"}}),
                )
            });
            let at = v
                .mark
                .points
                .first()
                .copied()
                .map_or(V::new(0.0, 0.0), core);
            out.push(finding(
                ArchAuditCheck::Viewmarks,
                codes::ARCH_VIEWMARK_TARGET_GONE,
                message,
                repair,
                vec![self.uid_of(e)],
                at,
                fix,
            ));
        }
        out
    }

    /// Objects without a level (docs/adr/0717 §3): a wall, a space, a column, a beam (docs/adr/8041 §1), a roof (docs/adr/8044
    /// §1), a railing (docs/adr/8045 §3), a stair, a ramp or a room separator on no level or on one the project lacks; each
    /// fixed by giving it `level` (`cad.levels.assign`) unless locked.
    pub(super) fn levels(&self, level: Option<&ArchLevel>) -> Vec<ArchAuditFinding> {
        let levels = self
            .doc
            .settings()
            .arch
            .as_ref()
            .map(|a| a.levels.as_slice())
            .unwrap_or_default();
        let mut out = Vec::new();
        for e in self.doc.entities() {
            if !crate::levels_assign::lacks_level(e, levels) {
                continue;
            }
            let first = |pts: &[Vec2]| pts.first().copied().map_or(V::new(0.0, 0.0), core);
            let (who, at) = match e {
                Entity::Wall(w) => ("Duvarın", first(&w.wall.pts)),
                Entity::Space(s) => ("Mahalın", space_point(&s.space.parts)),
                Entity::Column(c) => ("Kolonun", core(c.column.at)),
                Entity::Beam(b) => ("Kirişin", first(&b.beam.pts)),
                Entity::Roof(r) => ("Çatının", first(&r.roof.pts)),
                Entity::Railing(r) => ("Korkuluğun", first(&r.railing.pts)),
                Entity::Stair(s) => ("Merdivenin", first(&s.stair.pts)),
                Entity::Ramp(r) => ("Rampanın", first(&r.ramp.pts)),
                Entity::Polyline(p) => ("Mahal ayırıcının", first(&p.pts)),
                _ => continue,
            };
            let message = match e.own_level() {
                Some(id) => format!("{who} katı “{id}” projede yok."),
                None => format!("{who} katı yok; projede {} kat var.", levels.len()),
            };
            let fix = level.filter(|_| !self.locked(e)).map(|l| {
                fix(
                    format!("Katını {} yap", l.name),
                    "cad.levels.assign",
                    json!({"level": l.id, "uids": [self.uid_of(e)]}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Levels,
                codes::ARCH_LEVEL_MISSING,
                message,
                "Düzelt ya da Kata ver ile katını verin; Öznitelikler'de Kat (L) de seçilir.",
                vec![self.uid_of(e)],
                at,
                fix,
            ));
        }
        out
    }
}

impl Audit<'_> {
    /// The ramps measured against `profile` (docs/adr/0723 §4): too steep for their rise, a long run too steep, a landing
    /// too short, too narrow where they turn. The last two are fixed by `cad.arch.edit` unless locked; the first two
    /// need the ramp drawn again (longer, or with Rampa's En uzun kol).
    pub(super) fn accessibility(
        &self,
        profile: Option<&(String, kentos_commands::RampRules)>,
    ) -> Vec<ArchAuditFinding> {
        let Some((profile_id, rules)) = profile else {
            return Vec::new();
        };
        let n = |v: f64| format!("{v}");
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::Ramp(r) = e else { continue };
            let shape = kentos_formats::arch_elements::core_ramp(&r.ramp);
            let kentos_geometry_core::entity::Shape::Ramp { pts, ramp } = &shape else {
                continue;
            };
            let walk = arch::Walk::of(pts);
            let run = arch::ramp_run(&walk, ramp);
            let rise = r.ramp.rise.abs();
            let uid = self.uid_of(e);
            let start = pts.first().copied().unwrap_or(V::new(0.0, 0.0));
            if run > 1e-9 && rise > 0.0 {
                let slope = rise / run * 100.0;
                if let Some(max) = rules.slope_for(rise)
                    && slope > max + 1e-9
                {
                    out.push(finding(
                        ArchAuditCheck::Accessibility,
                        codes::RAMP_SLOPE_OVER_PROFILE,
                        format!(
                            "Rampanın eğimi %{}; {} m kot farkı için en çok %{}.",
                            fixed(slope, 2),
                            fixed(rise, 2),
                            n(max)
                        ),
                        format!(
                            "Rampayı uzatın ya da kot farkını azaltın; eğim en çok %{} olmalı ({}, mevzuat onayı değildir).",
                            n(max),
                            profile_id
                        ),
                        vec![uid.clone()],
                        start,
                        None,
                    ));
                }
                for (k, (a, b)) in arch::ramp_runs(&walk, ramp).into_iter().enumerate() {
                    if b - a > rules.long_run.over + 1e-9 && slope > rules.long_run.max + 1e-9 {
                        out.push(finding(
                            ArchAuditCheck::Accessibility,
                            codes::RAMP_LONG_RUN_SLOPE,
                            format!(
                                "Rampanın {}. eğimli kolu {} m, eğimi %{}; {} m'den uzun kolda en çok %{}.",
                                k + 1,
                                fixed(b - a, 2),
                                fixed(slope, 2),
                                n(rules.long_run.over),
                                n(rules.long_run.max)
                            ),
                            "Rampayı En uzun kol ile ara sahanlıklı yeniden çizin ya da eğimini düşürün.",
                            vec![uid.clone()],
                            walk.point(a).0,
                            None,
                        ));
                    }
                }
            }
            let fixable = !self.locked(e);
            let lands = arch::ramp_landings(&walk, ramp);
            if let Some(&(a, b)) = lands.first()
                && ramp.landing() < rules.landing - 1e-9
            {
                out.push(finding(
                    ArchAuditCheck::Accessibility,
                    codes::RAMP_LANDING_SHORT,
                    format!("Rampanın sahanlığı {} m; en az {} m olmalı.", fixed(ramp.landing(), 2), fixed(rules.landing, 2)),
                    "Sahanlığı uzatın.",
                    vec![uid.clone()],
                    walk.point((a + b) / 2.0).0,
                    fixable.then(|| {
                        fix(
                            format!("Sahanlığı {} m yap", fixed(rules.landing, 2)),
                            "cad.arch.edit",
                            json!({"uids": [uid.clone()], "operation": {"kind": "set", "landing": rules.landing}}),
                        )
                    }),
                ));
            }
            if let Some(&k) = arch::turn_points(pts).first()
                && r.ramp.width < rules.turn - 1e-9
            {
                out.push(finding(
                    ArchAuditCheck::Accessibility,
                    codes::RAMP_TURN_NARROW,
                    format!(
                        "Rampa dönüşte {} m geniş; yön değiştiren sahanlık en az {} × {} m olmalı.",
                        fixed(r.ramp.width, 2),
                        fixed(rules.turn, 2),
                        fixed(rules.turn, 2)
                    ),
                    "Rampayı genişletin.",
                    vec![uid.clone()],
                    pts[k],
                    fixable.then(|| {
                        fix(
                            format!("Genişliği {} m yap", fixed(rules.turn, 2)),
                            "cad.arch.edit",
                            json!({"uids": [uid.clone()], "operation": {"kind": "set", "width": rules.turn}}),
                        )
                    }),
                ));
            }
        }
        out
    }
}

impl Audit<'_> {
    /// The stairs measured against `profile`'s stair rules (docs/adr/0724 §2): a riser too high, a tread too short, two
    /// risers and a tread outside their range, a flight too narrow, a landing shorter than the flight is wide, a winding
    /// stair's tread too narrow at its narrow end, a side without a railing. A flight's width, a landing and the
    /// railings are fixed by `cad.arch.edit` unless locked; the others need the stair designed again.
    pub(super) fn stairs(
        &self,
        profile: Option<&(String, kentos_commands::StairRules)>,
    ) -> Vec<ArchAuditFinding> {
        let mut out = self.stairs_own();
        let Some((profile_id, rules)) = profile else {
            return out;
        };
        for e in self.doc.entities() {
            let Entity::Stair(st) = e else { continue };
            let x = &st.stair;
            let shape = kentos_formats::arch_elements::core_stair(x);
            let kentos_geometry_core::entity::Shape::Stair { pts, stair } = &shape else {
                continue;
            };
            let uid = self.uid_of(e);
            let start = pts.first().copied().unwrap_or(V::new(0.0, 0.0));
            let fixable = !self.locked(e);
            let regulation = format!("{profile_id}, mevzuat onayı değildir");
            let mut say =
                |code: &str, message: String, repair: String, at: V, fix: Option<ArchAuditFix>| {
                    out.push(finding(
                        ArchAuditCheck::Stairs,
                        code,
                        message,
                        repair,
                        vec![uid.clone()],
                        at,
                        fix,
                    ));
                };
            if x.riser_height > rules.riser + 1e-9 {
                say(
                    codes::STAIR_RISER_OVER_PROFILE,
                    format!(
                        "Merdivenin rıhtı {} m; en çok {} m olmalı.",
                        fixed(x.riser_height, 3),
                        fixed(rules.riser, 2)
                    ),
                    format!("Rıht sayısını artırın; merdiven uzar ({regulation})."),
                    start,
                    None,
                );
            }
            if x.tread < rules.tread - 1e-9 {
                say(
                    codes::STAIR_TREAD_SHORT,
                    format!(
                        "Merdivenin basamağı {} m; en az {} m olmalı.",
                        fixed(x.tread, 3),
                        fixed(rules.tread, 2)
                    ),
                    format!("Basamağı derinleştirin; merdiven uzar ({regulation})."),
                    start,
                    None,
                );
            }
            let step = 2.0 * x.riser_height + x.tread;
            if step < rules.step[0] - 1e-9 || step > rules.step[1] + 1e-9 {
                say(
                    codes::STAIR_STEP_OVER_PROFILE,
                    format!(
                        "Merdivenin 2a+b'si {} m; {}–{} m olmalı.",
                        fixed(step, 3),
                        fixed(rules.step[0], 2),
                        fixed(rules.step[1], 2)
                    ),
                    format!("Rıhtı ya da basamağı değiştirin ({regulation})."),
                    start,
                    None,
                );
            }
            if x.width < rules.width - 1e-9 {
                say(
                    codes::STAIR_WIDTH_NARROW,
                    format!("Merdivenin kolu {} m geniş; en az {} m olmalı.", fixed(x.width, 2), fixed(rules.width, 2)),
                    format!("Merdiveni genişletin ({regulation})."),
                    start,
                    fixable.then(|| {
                        fix(
                            format!("Genişliği {} m yap", fixed(rules.width, 2)),
                            "cad.arch.edit",
                            json!({"uids": [uid.clone()], "operation": {"kind": "set", "width": rules.width}}),
                        )
                    }),
                );
            }
            let walk = arch::Walk::curved(pts, stair.bulge);
            if rules.landing_width
                && let Some(&(a, b)) = arch::stair_landings(&walk, stair).first()
                && stair.landing() < x.width - 1e-9
            {
                say(
                    codes::STAIR_LANDING_SHORT,
                    format!(
                        "Merdivenin sahanlığı {} m; en az kol genişliği ({} m) kadar olmalı.",
                        fixed(stair.landing(), 2),
                        fixed(x.width, 2)
                    ),
                    format!("Sahanlığı kol genişliği kadar yapın ({regulation})."),
                    walk.point((a + b) / 2.0).0,
                    fixable.then(|| {
                        fix(
                            "Sahanlığı kol genişliği yap",
                            "cad.arch.edit",
                            json!({"uids": [uid.clone()], "operation": {"kind": "set", "landing": null}}),
                        )
                    }),
                );
            }
            if let Some(inner) = arch::stair_measure(pts, stair).inner_tread
                && inner < rules.winder - 1e-9
            {
                say(
                    codes::STAIR_WINDER_NARROW,
                    format!(
                        "Döner merdivenin basamağı dar uçta {} m; en az {} m olmalı.",
                        fixed(inner, 3),
                        fixed(rules.winder, 2)
                    ),
                    format!("Yarıçapı büyütün ya da merdiveni daraltın ({regulation})."),
                    start,
                    None,
                );
            }
            if rules.both_railings && x.railings != Some(kentos_commands::Railings::Both) {
                let missing = match x.railings {
                    Some(kentos_commands::Railings::Left) => "Merdivenin sağ yanında korkuluk yok",
                    Some(kentos_commands::Railings::Right) => "Merdivenin sol yanında korkuluk yok",
                    _ => "Merdivende korkuluk yok",
                };
                say(
                    codes::STAIR_RAILING_MISSING,
                    format!("{missing}; iki yanında olmalı."),
                    format!("İki yanına korkuluk koyun ({regulation})."),
                    start,
                    fixable.then(|| {
                        fix(
                            "İki yana korkuluk koy",
                            "cad.arch.edit",
                            json!({"uids": [uid.clone()], "operation": {"kind": "set", "railings": "both"}}),
                        )
                    }),
                );
            }
        }
        out
    }
}

impl Audit<'_> {
    /// The stairs' own checks (docs/adr/0343 §2, 0713; docs/adr/0732 §4): a walking line too short for the risers, one
    /// longer than the stair, risers that do not make their level's height (fixed by taking the height from the level
    /// unless locked). Blondel's rule is information, not a finding.
    pub(super) fn stairs_own(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::Stair(st) = e else { continue };
            let uid = self.uid_of(e);
            let start = st.stair.pts.first().copied().map_or(V::new(0.0, 0.0), core);
            for w in crate::arch_elements::stair_warnings(self.doc, &st.stair, "stair") {
                let (message, repair, fix) = match w.code.as_str() {
                    codes::STAIR_SHORT => {
                        let (what, repair) = split(&w.message);
                        (what, repair, None)
                    }
                    codes::STAIR_LONG => (
                        w.message.clone(),
                        "Yolu son rıhtta bitirin (Merdiven'in Sığdır'ı) ya da rıht sayısını artırın.".to_owned(),
                        None,
                    ),
                    codes::STAIR_RISE_LEVEL => {
                        let (what, _) = split(&w.message);
                        let fix = (!self.locked(e)).then(|| {
                            fix(
                                "Yüksekliği kattan al",
                                "cad.arch.edit",
                                json!({"uids": [uid.clone()], "operation": {"kind": "set", "heightFromLevel": true}}),
                            )
                        });
                        (
                            what,
                            "Rıht yüksekliğini katın yüksekliğinden alın ya da rıht sayısını değiştirin.".to_owned(),
                            fix,
                        )
                    }
                    _ => continue,
                };
                out.push(finding(
                    ArchAuditCheck::Stairs,
                    &w.code,
                    message,
                    repair,
                    vec![uid.clone()],
                    start,
                    fix,
                ));
            }
        }
        out
    }

    /// The ramps' own checks (docs/adr/0343 §2, 0732 §4): no sloped run left after the landings, a given slope its rise
    /// and sloped run do not make (fixed by giving the slope they make unless locked).
    pub(super) fn ramps(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for e in self.doc.entities() {
            let Entity::Ramp(r) = e else { continue };
            let uid = self.uid_of(e);
            let start = r.ramp.pts.first().copied().map_or(V::new(0.0, 0.0), core);
            for w in crate::arch_elements::ramp_warnings(&r.ramp, "ramp") {
                let (message, repair, fix) = match w.code.as_str() {
                    codes::RAMP_NO_RUN => (
                        w.message.clone(),
                        "Yolu uzatın ya da sahanlığı kısaltın.".to_owned(),
                        None,
                    ),
                    codes::RAMP_SLOPE_MISMATCH => {
                        let shape = kentos_formats::arch_elements::core_ramp(&r.ramp);
                        let made = match &shape {
                            Shape::Ramp { pts, ramp } => {
                                let run = arch::ramp_run(&arch::Walk::of(pts), ramp);
                                (run > 1e-9).then(|| r.ramp.rise / run * 100.0)
                            }
                            _ => None,
                        };
                        let fix = made.filter(|_| !self.locked(e)).map(|slope| {
                            fix(
                                format!("Eğimi %{} yap", fixed(slope, 2)),
                                "cad.arch.edit",
                                json!({"uids": [uid.clone()], "operation": {"kind": "set", "slope": slope}}),
                            )
                        });
                        (
                            w.message.clone(),
                            "Eğimi yüksekliğin eğimli uzunluğa oranına eşitleyin ya da yüksekliği veya yolu değiştirin."
                                .to_owned(),
                            fix,
                        )
                    }
                    _ => continue,
                };
                out.push(finding(
                    ArchAuditCheck::Ramps,
                    &w.code,
                    message,
                    repair,
                    vec![uid.clone()],
                    start,
                    fix,
                ));
            }
        }
        out
    }

    /// Kitchen runs that no longer follow (docs/adr/0727 §5, 0732 §4): their wall gone or their recipe not laid; each
    /// released by its fix unless its layer is locked. A run none of whose objects is left is not said.
    pub(super) fn casework(&self) -> Vec<ArchAuditFinding> {
        let mut out = Vec::new();
        for run in self.doc.casework() {
            let Some(b) = run.broken else { continue };
            let uids: Vec<String> = run
                .members
                .iter()
                .map(|m| m.uid.to_text())
                .filter(|u| {
                    kentos_domain::Uuid::parse_str(u)
                        .ok()
                        .and_then(|u| self.doc.slot_of(u))
                        .is_some()
                })
                .collect();
            if uids.is_empty() {
                continue;
            }
            let message = match b {
                kentos_commands::CaseworkBreak::WallGone => {
                    "Mutfak dizisinin duvarı çizimde yok; dolaplar son yerlerinde duruyor."
                }
                kentos_commands::CaseworkBreak::NotBuilt => {
                    "Mutfak dizisi tarifinden kurulamıyor; dolaplar son yerlerinde duruyor."
                }
            };
            let fix = (!self.doc.layers().is_locked(&run.recipe.layer_id)).then(|| {
                fix(
                    "Diziyi bırak",
                    "cad.casework.edit",
                    json!({"run": run.id.to_text(), "edit": {"kind": "release"}}),
                )
            });
            out.push(finding(
                ArchAuditCheck::Casework,
                codes::ARCH_CASEWORK_BROKEN,
                message.into(),
                "Duvarı geri getirin ya da diziyi bırakın; bırakılan dizinin dolapları serbest nesneler olur.",
                uids,
                core(run.recipe.from),
                fix,
            ));
        }
        out
    }
}

/// The profiles asked, from the catalog: the ramp rules and the stair rules with their profiles' ids
/// (`invalid_arch_audit` for one the catalog lacks, or a second with ramp or with stair rules).
pub(super) type ProfileRules = (
    Option<(String, kentos_commands::RampRules)>,
    Option<(String, kentos_commands::StairRules)>,
);

pub(super) fn profiles_of(input: &ArchAudit) -> Result<ProfileRules, Stop> {
    let mut ramp = None;
    let mut stair = None;
    let refuse = |k: usize, words: String| {
        Stop::failed(error(
            codes::INVALID_ARCH_AUDIT,
            words,
            Some(format!("profiles[{k}]")),
        ))
    };
    for (k, id) in input.profiles.iter().enumerate() {
        let Some(p) = kentos_commands::arch_profile(id) else {
            let known: Vec<&str> = kentos_commands::ARCH_PROFILES
                .iter()
                .map(|(i, _)| *i)
                .collect();
            return Err(refuse(
                k,
                format!(
                    "“{id}” profili yok; şunlardan birini verin: {}.",
                    known.join(", ")
                ),
            ));
        };
        if let Some(r) = p.ramp {
            if ramp.is_some() {
                return Err(refuse(
                    k,
                    "Rampalar için bir profil verilir; ikinci rampa profilini kaldırın.".into(),
                ));
            }
            ramp = Some((p.id.clone(), r));
        }
        if let Some(s) = p.stair {
            if stair.is_some() {
                return Err(refuse(
                    k,
                    "Merdivenler için bir profil verilir; ikinci merdiven profilini kaldırın."
                        .into(),
                ));
            }
            stair = Some((p.id.clone(), s));
        }
    }
    Ok((ramp, stair))
}

/// The level a level finding's fix gives: `level`, the project's (`level_not_found`), or the ground level (the one at
/// elevation 0, else the first); none while the project has no levels.
pub(super) fn fix_level<'a>(
    doc: &'a Document,
    input: &ArchAudit,
) -> Result<Option<&'a ArchLevel>, Stop> {
    let levels = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.levels.as_slice())
        .unwrap_or_default();
    match &input.level {
        Some(id) => match levels.iter().find(|l| &l.id == id) {
            Some(l) => Ok(Some(l)),
            None => Err(Stop::failed(error(
                codes::LEVEL_NOT_FOUND,
                kentos_commands::level_problem(Some(id), levels)
                    .unwrap_or_else(|| format!("Projede “{id}” kimlikli kat yok.")),
                Some("level".into()),
            ))),
        },
        None => Ok(levels
            .iter()
            .find(|l| l.elevation == 0.0)
            .or(levels.first())),
    }
}

/// The part of the drawing asked (docs/adr/0732 §2), checked: its levels the project's (`level_not_found`), its objects
/// the drawing's (`entity_not_found`); the objects by their slots.
pub(super) struct Scope {
    pub(super) levels: Option<Vec<Option<String>>>,
    pub(super) uids: Option<HashSet<String>>,
}

pub(super) fn scope_of(doc: &Document, input: &ArchAudit) -> Result<Scope, Stop> {
    let Some(within) = &input.within else {
        return Ok(Scope {
            levels: None,
            uids: None,
        });
    };
    let levels = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.levels.as_slice())
        .unwrap_or_default();
    for (i, id) in within.levels.iter().flatten().enumerate() {
        if let Some(id) = id
            && !levels.iter().any(|l| &l.id == id)
        {
            return Err(Stop::failed(error(
                codes::LEVEL_NOT_FOUND,
                kentos_commands::level_problem(Some(id), levels)
                    .unwrap_or_else(|| format!("Projede “{id}” kimlikli kat yok.")),
                Some(format!("within.levels[{i}]")),
            )));
        }
    }
    for (i, u) in within.uids.iter().flatten().enumerate() {
        if kentos_domain::Uuid::parse_str(u)
            .ok()
            .and_then(|u| doc.slot_of(u))
            .is_none()
        {
            return Err(Stop::failed(error(
                codes::ENTITY_NOT_FOUND,
                format!("“{u}” kimlikli nesne çizimde yok."),
                Some(format!("within.uids[{i}]")),
            )));
        }
    }
    Ok(Scope {
        levels: within.levels.clone(),
        uids: within.uids.as_ref().map(|u| u.iter().cloned().collect()),
    })
}

impl Scope {
    /// Whether finding `f` is in the part asked: one of its objects on one of the levels, one of them among the objects.
    pub(super) fn holds(&self, doc: &Document, f: &ArchAuditFinding) -> bool {
        let by_uid = |u: &str| {
            kentos_domain::Uuid::parse_str(u)
                .ok()
                .and_then(|u| doc.slot_of(u))
                .and_then(|s| doc.get(s))
        };
        let on_level = self.levels.as_ref().is_none_or(|levels| {
            f.uids.iter().any(|u| {
                let level = by_uid(u).and_then(|e| e.level(by_uid)).map(str::to_owned);
                levels.contains(&level)
            })
        });
        on_level
            && self
                .uids
                .as_ref()
                .is_none_or(|set| f.uids.iter().any(|u| set.contains(u)))
    }
}

/// Every finding of the groups asked, in their order, each with its lasting key (`#2`, `#3` for a second and a third
/// alike, docs/adr/0732 §1); the codes those groups could find (a profile's only when it is asked).
pub(super) fn found(
    doc: &Document,
    input: &ArchAudit,
) -> Result<(Vec<ArchAuditFinding>, HashSet<&'static str>), Stop> {
    let limits = limits(input)?;
    let (ramp_rules, stair_rules) = profiles_of(input)?;
    let level = fix_level(doc, input)?;
    let audit = Audit { doc };
    // The doors (docs/adr/0772 §5), the fixtures (docs/adr/8025) and the regulation (docs/adr/8033) only when asked by
    // name: an older call's findings stay as they were. Denetim's panel asks for every group by name.
    let asked = |c: ArchAuditCheck| {
        input.checks.contains(&c)
            || (input.checks.is_empty()
                && !matches!(
                    c,
                    ArchAuditCheck::Doors | ArchAuditCheck::Fixtures | ArchAuditCheck::Regulation
                ))
    };
    let mut findings = Vec::new();
    let mut run: HashSet<&'static str> = HashSet::new();
    for (check, codes) in CODES {
        if !asked(check) {
            continue;
        }
        run.extend(codes.iter().copied().filter(|c| {
            (ramp_rules.is_some() || !RAMP_PROFILE_CODES.contains(c))
                && (stair_rules.is_some() || !STAIR_PROFILE_CODES.contains(c))
                && (input.door_approach.is_some()
                    || ![codes::ARCH_DOOR_PULL_BLOCKED, codes::ARCH_DOOR_PUSH_BLOCKED].contains(c))
        }));
        let mut found = match check {
            ArchAuditCheck::Walls => {
                let mut f = audit.walls(&limits);
                f.extend(audit.separators());
                f
            }
            ArchAuditCheck::Openings => audit.openings(),
            ArchAuditCheck::Spaces => audit.spaces(&limits),
            ArchAuditCheck::Numbers => audit.numbers(),
            ArchAuditCheck::Tags => audit.tags(),
            ArchAuditCheck::Dimensions => audit.dimensions(),
            ArchAuditCheck::Grids => audit.grids(),
            ArchAuditCheck::Columns => audit.columns(),
            ArchAuditCheck::Viewmarks => audit.viewmarks(),
            ArchAuditCheck::Levels => audit.levels(level),
            ArchAuditCheck::Accessibility => audit.accessibility(ramp_rules.as_ref()),
            ArchAuditCheck::Stairs => audit.stairs(stair_rules.as_ref()),
            ArchAuditCheck::Ramps => audit.ramps(),
            ArchAuditCheck::Casework => audit.casework(),
            ArchAuditCheck::Doors => crate::door_audit::findings(
                doc,
                input.min_clear_width,
                input.door_approach,
                |code, message, repair, slots, at, nature, turn| {
                    // Its fix: the door turned (docs/adr/0787 §1), not on a locked layer.
                    let fix = turn.zip(slots.first()).and_then(|((label, what), door)| {
                        let e = doc.get(*door)?;
                        (!audit.locked(e)).then(|| {
                            fix(
                                label,
                                "cad.openings.edit",
                                json!({"uids": [audit.uid(*door)], "operation": {"kind": "flip", "what": what}}),
                            )
                        })
                    });
                    let mut f = finding(
                        ArchAuditCheck::Doors,
                        code,
                        message,
                        repair,
                        slots.iter().map(|s| audit.uid(*s)).collect(),
                        at,
                        fix,
                    );
                    f.nature = Some(nature);
                    f
                },
            ),
            ArchAuditCheck::Program => crate::program_check::findings(doc),
            // Mevzuat (docs/adr/8033): each finding naming its article.
            ArchAuditCheck::Regulation => crate::regulation_audit::findings(
                doc,
                |code, message, repair, slots, at, rule, offer| {
                    let uids = slots.iter().map(|s| audit.uid(*s)).collect();
                    // A stair's or a ramp's fix (docs/adr/8034): cad.arch.edit on it, not on a locked layer; a slab's edge
                    // cad.slabs.edit (docs/adr/8045 §4); an elevator's or a parking place's block its parameters (§5, §6).
                    let fix = offer.zip(slots.first()).and_then(|(o, s)| {
                        let e = doc.get(*s)?;
                        (!audit.locked(e)).then(|| {
                            let command = o.command.unwrap_or("cad.arch.edit");
                            let uid = audit.uid(*s);
                            let input = if command == crate::block_values::PARAMETERS {
                                json!({"operation": "set", "uids": [uid], "values": o.operation})
                            } else {
                                json!({"uids": [uid], "operation": o.operation})
                            };
                            fix(o.label, command, input)
                        })
                    });
                    let mut f = finding(
                        ArchAuditCheck::Regulation,
                        code,
                        message,
                        repair,
                        uids,
                        at,
                        fix,
                    );
                    f.rule = Some(rule);
                    f
                },
            ),
            ArchAuditCheck::Fixtures => {
                crate::fixture_audit::findings(doc, |code, message, repair, slots, at, turn| {
                    // A door's fix: the door turned (docs/adr/0787 §1), not on a locked layer.
                    let fix = turn.zip(slots.get(1)).and_then(|((label, what), door)| {
                    let e = doc.get(*door)?;
                    (!audit.locked(e)).then(|| {
                        fix(
                            label,
                            "cad.openings.edit",
                            json!({"uids": [audit.uid(*door)], "operation": {"kind": "flip", "what": what}}),
                        )
                    })
                });
                    let mut f = finding(
                        ArchAuditCheck::Fixtures,
                        code,
                        message,
                        repair,
                        slots.iter().map(|s| audit.uid(*s)).collect(),
                        at,
                        fix,
                    );
                    f.nature = Some(kentos_commands::ArchAuditNature::Passage);
                    f
                })
            }
        };
        let rank = |code: &str| codes.iter().position(|c| *c == code).unwrap_or(codes.len());
        // Stable: within one code and one place, the order they were found in.
        found.sort_by(|a, b| {
            rank(&a.code)
                .cmp(&rank(&b.code))
                .then(a.at.x.total_cmp(&b.at.x))
                .then(a.at.y.total_cmp(&b.at.y))
        });
        findings.extend(found);
    }
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for f in &mut findings {
        let n = seen.entry(f.key.clone()).or_insert(0);
        *n += 1;
        if *n > 1 {
            f.key = format!("{}#{n}", f.key);
        }
    }
    Ok((findings, run))
}

/// A stored exception laid on a finding (docs/adr/0732 §3): its note, and an exception while the finding is as it was
/// then, lapsed once it changed.
pub(super) fn laid(exceptions: &[kentos_commands::ArchAuditException], f: &mut ArchAuditFinding) {
    if let Some(x) = exceptions.iter().find(|x| x.key == f.key) {
        f.note = x.note.clone();
        if x.digest == finding_digest(f) {
            f.exception = true;
        } else {
            f.lapsed = true;
        }
    }
}

/// Whether a finding is listed in `view`.
pub(super) fn listed(view: ArchAuditExceptionView, f: &ArchAuditFinding) -> bool {
    match view {
        ArchAuditExceptionView::Hide => !f.exception,
        ArchAuditExceptionView::Show => true,
        ArchAuditExceptionView::Only => f.exception || f.lapsed,
    }
}

/// The project's exceptions laid on findings the command does not make — a standards package's (docs/adr/8078) — as
/// its own answer lays them: those `view` lists, and how many are exceptions (listed or not) and how many lapsed.
pub fn lay_exceptions(
    doc: &Document,
    findings: Vec<ArchAuditFinding>,
    view: ArchAuditExceptionView,
) -> (Vec<ArchAuditFinding>, u32, u32) {
    let exceptions = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.audit_exceptions.as_slice())
        .unwrap_or_default();
    let (mut excepted, mut lapsed) = (0u32, 0u32);
    let mut out = Vec::new();
    for mut f in findings {
        laid(exceptions, &mut f);
        excepted += u32::from(f.exception);
        lapsed += u32::from(f.lapsed);
        if listed(view, &f) {
            out.push(f);
        }
    }
    (out, excepted, lapsed)
}

/// The answer and its warnings: the findings in the part asked, the project's exceptions laid on them (docs/adr/0732
/// §3) and listed as asked.
pub(super) fn answer(
    doc: &Document,
    input: &ArchAudit,
) -> Result<(ArchAudited, Vec<CommandWarning>), Stop> {
    // The options a set does not show are not built (docs/adr/0788 §5): the audit reads the drawing without them.
    let built = crate::options_edit::primary_view(doc);
    let (all, run) = found(built.as_ref().unwrap_or(doc), input)?;
    let scope = scope_of(doc, input)?;
    let exceptions = doc
        .settings()
        .arch
        .as_ref()
        .map(|a| a.audit_exceptions.as_slice())
        .unwrap_or_default();
    let stale: Vec<String> = exceptions
        .iter()
        .filter(|x| run.contains(x.code.as_str()) && !all.iter().any(|f| f.key == x.key))
        .map(|x| x.key.clone())
        .collect();
    let view = input.exceptions.unwrap_or_default();
    let (mut outside, mut excepted, mut lapsed) = (0u32, 0u32, 0u32);
    let mut findings = Vec::new();
    for mut f in all {
        if !scope.holds(doc, &f) {
            outside += 1;
            continue;
        }
        laid(exceptions, &mut f);
        excepted += u32::from(f.exception);
        lapsed += u32::from(f.lapsed);
        if listed(view, &f) {
            findings.push(f);
        }
    }
    let warnings = (lapsed > 0)
        .then(|| CommandWarning {
            code: codes::EXCEPTION_LAPSED.into(),
            message: format!(
                "{lapsed} istisnanın bulgusu verildiğinden beri değişti; bulgular yeniden açık. İstisnayı yeniden verin ya da kaldırın."
            ),
            path: None,
        })
        .into_iter()
        .collect();
    Ok((
        ArchAudited {
            findings,
            outside,
            excepted,
            stale,
            revision: doc.revision().to_string(),
            // The standards package's, given by the host that runs Python (docs/adr/8078).
            rule_set: None,
        },
        warnings,
    ))
}

/// Every finding of `input`'s groups with its key, the part asked and the exceptions left aside (`cad.arch.exceptions`
/// names findings by them), and the codes they could find.
pub(crate) fn every_finding(
    doc: &Document,
    input: &ArchAudit,
) -> Result<(Vec<ArchAuditFinding>, HashSet<&'static str>), Stop> {
    found(doc, input)
}

pub fn validate(cx: &ExecutionContext<'_>, input: &ArchAudit) -> CommandResult<()> {
    checks::passed(
        limits(input)
            .and_then(|_| profiles_of(input).map(|_| ()))
            .and_then(|_| fix_level(cx.doc, input).map(|_| ()))
            .and_then(|_| scope_of(cx.doc, input).map(|_| ())),
    )
}

/// The findings; the same answer as [`execute`].
pub fn plan(cx: &ExecutionContext<'_>, input: &ArchAudit) -> CommandResult<ArchAudited> {
    plan_in(cx.doc, input)
}

/// The findings without a context, for a panel.
pub fn plan_in(doc: &Document, input: &ArchAudit) -> CommandResult<ArchAudited> {
    checks::completed_with(answer(doc, input))
}

/// The findings. Writes nothing.
pub fn execute(cx: &mut ExecutionContext<'_>, input: ArchAudit) -> CommandResult<ArchAudited> {
    plan_in(cx.doc, &input)
}
