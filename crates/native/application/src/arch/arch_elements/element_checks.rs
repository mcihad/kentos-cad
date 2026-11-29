//! Columns, stairs and ramps checked (arch_elements.rs re-exports it).

use super::*;

pub(super) fn columns_check(doc: &Document, input: &ColumnsCreate) -> Result<Checked, Stop> {
    if input.columns.is_empty() && input.crossings.is_none() {
        return Err(fail(
            codes::NO_OBJECTS,
            "Yazılacak kolon verilmedi. Kolonlar (columns) ya da aks kesişimleri (crossings) verin."
                .into(),
            "columns",
        ));
    }
    too_many(
        input.columns.len(),
        codes::INVALID_COLUMN,
        "kolon",
        "columns",
    )?;
    let mut tag = input.tag_start.clone();
    let mut next_tag = |own: &Option<String>| -> Option<String> {
        if own.is_some() {
            return own.clone();
        }
        let t = tag.clone()?;
        tag = Some(kentos_commands::next_label(&t));
        Some(t)
    };
    let mut made: Vec<Made> = Vec::new();
    for (i, n) in input.columns.iter().enumerate() {
        let at = format!("columns[{i}]");
        if let Some(p) = n.at {
            checks::point(p, "Kolonun merkezinin", &format!("{at}.at"))?;
        }
        finite_each(
            &[
                (Some(n.width), "width", "En"),
                (n.depth, "depth", "Boy"),
                (n.legs.map(|l| l[0]), "legs[0]", "L kolonun kolu"),
                (n.legs.map(|l| l[1]), "legs[1]", "L kolonun kolu"),
                (n.rotation, "rotation", "Dönüş"),
                (n.height, "height", "Yükseklik"),
            ],
            &at,
        )?;
        if n.at.is_none() && n.grids.is_none() {
            return Err(fail(
                codes::INVALID_COLUMN,
                "Kolonun yeri verilmedi: merkezini (at) ya da iki aksını (grids) verin.".into(),
                &at,
            ));
        }
        let c = ColumnFields {
            at: n.at.unwrap_or(Vec2 { x: 0.0, y: 0.0 }),
            shape: n.shape.unwrap_or_default(),
            width: n.width,
            depth: n.depth,
            legs: n.legs,
            rotation: n.rotation.unwrap_or(0.0),
            anchor: n.anchor.unwrap_or_default(),
            kind: n.kind.clone(),
            tag: next_tag(&n.tag),
            fill: n.fill.unwrap_or(false),
            material: n.material.clone(),
            grids: n.grids.clone(),
            place: None,
            broken: None,
            height: n.height,
            member: n.member.clone(),
            arch: n.arch.clone().unwrap_or_default(),
        };
        column_valid(&c, &at)?;
        let c = settled_on(doc, c, n.at.is_some(), &at)?;
        crate::walls::level_known(doc, &c.arch, &format!("{at}.arch.level"))?;
        made.push((
            at,
            n.attrs.clone(),
            Box::new(move |base| {
                Entity::Column(ColumnEntity {
                    base,
                    column: Box::new(c),
                })
            }),
        ));
    }
    if let Some(x) = &input.crossings {
        finite_each(
            &[
                (Some(x.width), "width", "En"),
                (x.depth, "depth", "Boy"),
                (x.legs.map(|l| l[0]), "legs[0]", "L kolonun kolu"),
                (x.legs.map(|l| l[1]), "legs[1]", "L kolonun kolu"),
                (x.rotation, "rotation", "Dönüş"),
            ],
            "crossings",
        )?;
        if x.grids.len() < 2 {
            return Err(fail(
                codes::INVALID_COLUMN,
                "Aks kesişimleri için en az iki aks verin.".into(),
                "crossings.grids",
            ));
        }
        let mut grids = Vec::with_capacity(x.grids.len());
        for (k, uid) in x.grids.iter().enumerate() {
            let g = grid_named(doc, uid, &format!("crossings.grids[{k}]"))?;
            grids.push((uid.clone(), arch_follow::grid_edge(&g), g));
        }
        let arch = x.arch.clone().unwrap_or_default();
        crate::walls::level_known(doc, &arch, "crossings.arch.level")?;
        for (i, (ua, ea, ga)) in grids.iter().enumerate() {
            for (ub, eb, gb) in &grids[i + 1..] {
                let (Some(ea), Some(eb)) = (ea, eb) else {
                    continue;
                };
                for p in arch::grid_crossings(ea, eb) {
                    let c = ColumnFields {
                        at: Vec2 { x: p.x, y: p.y },
                        shape: x.shape.unwrap_or_default(),
                        width: x.width,
                        depth: x.depth,
                        legs: x.legs,
                        rotation: x.rotation.unwrap_or(0.0),
                        anchor: x.anchor.unwrap_or_default(),
                        kind: x.kind.clone(),
                        tag: next_tag(&None),
                        fill: x.fill.unwrap_or(false),
                        material: None,
                        grids: Some(vec![ua.clone(), ub.clone()]),
                        place: Some(arch_follow::place_of(&ga.label, &gb.label)),
                        broken: None,
                        height: None,
                        member: None,
                        arch: arch.clone(),
                    };
                    column_valid(&c, "crossings")?;
                    made.push((
                        "crossings".into(),
                        None,
                        Box::new(move |base| {
                            Entity::Column(ColumnEntity {
                                base,
                                column: Box::new(c),
                            })
                        }),
                    ));
                }
            }
        }
        too_many(made.len(), codes::INVALID_COLUMN, "kolon", "crossings")?;
    }
    finish(
        doc,
        &input.layer_id,
        input.line_weight,
        input.expected_revision.as_deref(),
        made,
        &input.color,
        Vec::new(),
    )
}

pub(super) fn stairs_check(doc: &Document, input: &StairsCreate) -> Result<Checked, Stop> {
    if input.stairs.is_empty() {
        return Err(fail(
            codes::NO_OBJECTS,
            "Yazılacak merdiven verilmedi. En az bir merdivenin yürüme çizgisini ve ölçülerini verin."
                .into(),
            "stairs",
        ));
    }
    too_many(
        input.stairs.len(),
        codes::INVALID_STAIR,
        "merdiven",
        "stairs",
    )?;
    let mut warnings = Vec::new();
    let mut made: Vec<Made> = Vec::new();
    for (i, n) in input.stairs.iter().enumerate() {
        let at = format!("stairs[{i}]");
        points(&n.pts, &at)?;
        for (k, b) in n.bulges.iter().flatten().enumerate() {
            checks::finite(
                *b,
                "Büküm",
                "Sonlu bir sayı verin.",
                &format!("{at}.bulges[{k}]"),
            )?;
        }
        finite_each(
            &[
                (Some(n.width), "width", "Genişlik"),
                (Some(n.riser_height), "riserHeight", "Rıht yüksekliği"),
                (Some(n.tread), "tread", "Basamak derinliği"),
                (n.landing, "landing", "Sahanlık"),
                (n.height, "height", "Yükseklik"),
                (n.max_riser, "maxRiser", "En fazla rıht"),
                (n.cut_height, "cutHeight", "Kesme yüksekliği"),
                (n.post, "post", "Merkez direği"),
            ],
            &at,
        )?;
        // Its rise its level's height (docs/adr/0724 §1): the level's, drawn as a height given would be.
        let bound = n.height_from_level == Some(true);
        let height = if bound {
            Some(level_height(doc, n, &at)?)
        } else {
            n.height
        };
        let (risers, riser_height, high) = designed(n, height, &at)?;
        if n.cut_height.is_some() && n.cut.is_some() {
            return Err(fail(
                codes::INVALID_STAIR,
                "Kesme çizgisi ya rıhtla (cut) ya yükseklikle (cutHeight) verilir; ikisini birden vermeyin.".into(),
                &format!("{at}.cutHeight"),
            ));
        }
        let mut s = StairFields {
            pts: n.pts.clone(),
            bulges: n.bulges.clone(),
            width: n.width,
            risers,
            riser_height,
            tread: n.tread,
            landing: n.landing,
            cut: n.cut,
            numbering: n.numbering.unwrap_or(false),
            railings: n.railings,
            height_from_level: bound,
            post: n.post,
            winders: n.winders,
            arch: n.arch.clone().unwrap_or_default(),
        };
        stair_valid(&s, &at)?;
        if let Some(h) = n.cut_height {
            positive_or(h, "cutHeight", "Kesme yüksekliği", &at)?;
            // The last riser wholly under the cut plane; at least the first, at most the last.
            let under = (h / s.riser_height + 1e-9).floor();
            s.cut = Some(under.clamp(1.0, f64::from(s.risers)) as u32);
        }
        if n.fit == Some(true) {
            (s.pts, s.bulges) = fitted(&s, &at)?;
            stair_valid(&s, &at)?;
        }
        crate::walls::level_known(doc, &s.arch, &format!("{at}.arch.level"))?;
        warnings.extend(stair_warnings(doc, &s, &at));
        if let Some(max) = high {
            warnings.push(CommandWarning {
                code: codes::STAIR_RISER_HIGH.into(),
                message: format!(
                    "{} rıhtla rıht {} m; en fazla {} m verildi. Rıht sayısını artırın ya da boş bırakın (yükseklikten hesaplanır).",
                    s.risers,
                    kentos_geometry_core::display::fixed(s.riser_height, 3),
                    kentos_geometry_core::display::fixed(max, 3)
                ),
                path: Some(at.clone()),
            });
        }
        made.push((
            at,
            n.attrs.clone(),
            Box::new(move |base| {
                Entity::Stair(StairEntity {
                    base,
                    stair: Box::new(s),
                })
            }),
        ));
    }
    finish(
        doc,
        &input.layer_id,
        input.line_weight,
        input.expected_revision.as_deref(),
        made,
        &input.color,
        warnings,
    )
}

/// `v` above zero and at most 100, else `invalid_stair` at the field in the fields' own words.
pub(super) fn positive_or(v: f64, field: &str, whose: &str, at: &str) -> Result<(), Stop> {
    if v.is_finite() && v > 0.0 && v <= 100.0 {
        return Ok(());
    }
    Err(fail(
        codes::INVALID_STAIR,
        format!("{whose} {v}; sıfırdan büyük, en çok 100 olmalı."),
        &format!("{at}.{field}"),
    ))
}

/// The height of a stair's level for `heightFromLevel` (docs/adr/0724 §1): not with `height`, its level given and the
/// project's (`level_not_found`), the level with a height.
pub(super) fn level_height(
    doc: &Document,
    n: &kentos_commands::NewStair,
    at: &str,
) -> Result<f64, Stop> {
    let field = format!("{at}.heightFromLevel");
    if n.height.is_some() {
        return Err(fail(
            codes::INVALID_STAIR,
            "Yükseklik ya kendisi (height) ya katından (heightFromLevel) verilir; ikisi birden verilmez.".into(),
            &field,
        ));
    }
    let arch = n.arch.clone().unwrap_or_default();
    let Some(id) = arch.level.as_deref() else {
        return Err(fail(
            codes::INVALID_STAIR,
            "Merdivenin yüksekliği kata bağlı ama merdivenin katı yok. Merdivene kat verin ya da yüksekliğini yazın."
                .into(),
            &field,
        ));
    };
    crate::walls::level_known(doc, &arch, &format!("{at}.arch.level"))?;
    let level = doc
        .settings()
        .arch
        .as_ref()
        .and_then(|a| a.levels.iter().find(|l| l.id == id));
    match level
        .and_then(|l| l.height)
        .filter(|h| h.is_finite() && *h > 0.0)
    {
        Some(h) => Ok(h),
        None => Err(fail(
            codes::INVALID_STAIR,
            format!(
                "“{}” katının yüksekliği yok; merdiven onu izleyemez. Proje ayarları › Mimari'de katın yüksekliğini verin ya da merdivenin yüksekliğini yazın.",
                level.map_or(id, |l| l.name.as_str())
            ),
            &field,
        )),
    }
}

/// A stair whose rise is its level's height (docs/adr/0724 §1) with its riser height read from it, as the document
/// keeps it; unchanged when the level has no height.
pub(crate) fn stair_level_bound(doc: &Document, s: &mut StairFields) {
    let levels = doc
        .settings()
        .arch
        .as_ref()
        .map_or(&[][..], |a| a.levels.as_slice());
    if let Some(h) = s.level_riser(levels) {
        s.riser_height = h;
    }
}

/// A stair's risers and their height (docs/adr/0704 §1): as given, or from its height (`height`, or its level's for
/// `heightFromLevel`): its risers given or as many as keep each under its highest riser, each `height / risers` high.
/// Third, the highest riser a given count exceeds.
pub(super) fn designed(
    n: &kentos_commands::NewStair,
    height: Option<f64>,
    at: &str,
) -> Result<(u32, f64, Option<f64>), Stop> {
    let Some(h) = height else {
        if n.max_riser.is_some() {
            return Err(fail(
                codes::INVALID_STAIR,
                "En fazla rıht yalnız yükseklikle kullanılır; merdivenin yüksekliğini verin."
                    .into(),
                &format!("{at}.maxRiser"),
            ));
        }
        return Ok((n.risers, n.riser_height, None));
    };
    if n.riser_height != 0.0 {
        return Err(fail(
            codes::INVALID_STAIR,
            "Yükseklik verildi; rıht yüksekliği ondan hesaplanır. Rıht yüksekliğini vermeyin ya da yüksekliği kaldırın."
                .into(),
            &format!("{at}.riserHeight"),
        ));
    }
    positive_or(h, "height", "Merdivenin yüksekliği", at)?;
    let max = n.max_riser.unwrap_or(kentos_commands::DEFAULT_MAX_RISER);
    positive_or(max, "maxRiser", "En fazla rıht", at)?;
    let count = if n.risers > 0 {
        f64::from(n.risers)
    } else {
        (h / max - 1e-9).ceil()
    };
    if n.risers == 0 && count > f64::from(kentos_commands::MAX_RISERS) {
        return Err(fail(
            codes::INVALID_STAIR,
            format!(
                "{} m yükseklik en fazla {} m rıhtla {count} rıht ister; en çok {} olur. Rıhtı yükseltin ya da yüksekliği bölün.",
                kentos_geometry_core::display::fixed(h, 3),
                kentos_geometry_core::display::fixed(max, 3),
                kentos_commands::MAX_RISERS
            ),
            &format!("{at}.height"),
        ));
    }
    let riser = h / count;
    let high = (n.risers > 0 && n.max_riser.is_some() && riser > max + 1e-9).then_some(max);
    Ok((count as u32, riser, high))
}

/// The stair's walking line ending at its last riser (docs/adr/0704 §1), its last point moved along its last segment;
/// a curved stair's round its arc's centre (docs/adr/0709), its bulge with it.
pub(super) fn fitted(s: &StairFields, at: &str) -> Result<(Vec<Vec2>, Option<Vec<f64>>), Stop> {
    let shape = kentos_formats::arch_elements::core_stair(s);
    let kentos_geometry_core::entity::Shape::Stair { pts, stair } = &shape else {
        unreachable!("core_stair makes a stair");
    };
    if stair.bulge != 0.0 {
        let Some((end, bulge)) = arch::stair_fit_arc(pts, stair) else {
            return Err(fail(
                codes::INVALID_STAIR,
                "Döner merdiven rıhtlara göre bitirilemiyor: rıhtlar yürüme çizgisinde tam bir turdan uzun. Yarıçapı büyütün, basamağı kısaltın ya da yüksekliği bölün."
                    .into(),
                &format!("{at}.fit"),
            ));
        };
        let mut out = s.pts.clone();
        out[1] = Vec2 { x: end.x, y: end.y };
        return Ok((out, Some(vec![bulge, 0.0])));
    }
    let Some(end) = arch::stair_fit_end(pts, stair) else {
        return Err(fail(
            codes::INVALID_STAIR,
            "Son kol rıhtlara göre bitirilemiyor: rıhtlar son kola varmadan bitiyor. Son dönüşü başa yaklaştırın, rıht ekleyin ya da son kolu tıklanan yerde bitirin."
                .into(),
            &format!("{at}.fit"),
        ));
    };
    let mut out = s.pts.clone();
    if let Some(last) = out.last_mut() {
        *last = Vec2 { x: end.x, y: end.y };
    }
    Ok((out, s.bulges.clone()))
}

/// A ramp bound to its level (docs/adr/0723 §2) with its base read from it: the level's elevation plus its offset, as
/// the document keeps it. Its level is known (checked before).
pub(crate) fn level_bound(doc: &Document, r: &mut RampFields) {
    let levels = doc
        .settings()
        .arch
        .as_ref()
        .map_or(&[][..], |a| a.levels.as_slice());
    if let Some(z) = r.bound_base(levels) {
        r.base = Some(z);
    }
}

/// The longest sloped run `maxRun` may ask for (docs/adr/0723 §1).
pub(super) const MAX_RAMP_RUN: f64 = 100.0;

/// The ramp's line ending where its sloped length is its rise over its slope (docs/adr/0705 §1), its last point moved
/// along its last segment.
pub(super) fn ramp_fitted(r: &RampFields, at: &str) -> Result<Vec<Vec2>, Stop> {
    let refuse = |words: &str| {
        Err(fail(
            codes::INVALID_RAMP,
            words.into(),
            &format!("{at}.fit"),
        ))
    };
    if r.slope.is_none() {
        return refuse(
            "Eğim verilmedi; son kol eğime göre bitirilemez. Eğimi verin ya da son kolu tıklanan yerde bitirin.",
        );
    }
    if r.rise == 0.0 {
        return refuse(
            "Kot farkı sıfır; eğimli uzunluk yok, son kol eğime göre bitirilemez. Kot farkını verin ya da son kolu tıklanan yerde bitirin.",
        );
    }
    let shape = kentos_formats::arch_elements::core_ramp(r);
    let kentos_geometry_core::entity::Shape::Ramp { pts, ramp } = &shape else {
        unreachable!("core_ramp makes a ramp");
    };
    let Some(end) = arch::ramp_fit_end(pts, ramp) else {
        return refuse(
            "Son kol eğime göre bitirilemiyor: eğimli uzunluk son kolun sahanlığı bitmeden doluyor. Son dönüşü başa yaklaştırın ya da son kolu tıklanan yerde bitirin.",
        );
    };
    let mut out = r.pts.clone();
    if let Some(last) = out.last_mut() {
        *last = Vec2 { x: end.x, y: end.y };
    }
    Ok(out)
}

pub(super) fn ramps_check(doc: &Document, input: &RampsCreate) -> Result<Checked, Stop> {
    if input.ramps.is_empty() {
        return Err(fail(
            codes::NO_OBJECTS,
            "Yazılacak rampa verilmedi. En az bir rampanın orta çizgisini ve ölçülerini verin."
                .into(),
            "ramps",
        ));
    }
    too_many(input.ramps.len(), codes::INVALID_RAMP, "rampa", "ramps")?;
    let mut warnings = Vec::new();
    let mut made: Vec<Made> = Vec::new();
    for (i, n) in input.ramps.iter().enumerate() {
        let at = format!("ramps[{i}]");
        points(&n.pts, &at)?;
        finite_each(
            &[
                (Some(n.width), "width", "Genişlik"),
                (Some(n.rise), "rise", "Yükseklik"),
                (n.slope, "slope", "Eğim"),
                (n.base, "base", "Başlangıç kotu"),
                (n.base_offset, "baseOffset", "Kata göre başlangıç kotu"),
                (n.landing, "landing", "Sahanlık"),
            ],
            &at,
        )?;
        if n.base.is_some() && n.base_offset.is_some() {
            return Err(fail(
                codes::INVALID_RAMP,
                "Başlangıç kotu ya kendisi (base) ya da kata göre (baseOffset) verilir; ikisi birden verilmez.".into(),
                &format!("{at}.baseOffset"),
            ));
        }
        let mut r = RampFields {
            pts: n.pts.clone(),
            width: n.width,
            rise: n.rise,
            slope: n.slope,
            base: n.base,
            base_offset: n.base_offset,
            landing: n.landing,
            railings: n.railings,
            arch: n.arch.clone().unwrap_or_default(),
        };
        ramp_valid(&r, &at)?;
        if n.fit == Some(true) {
            r.pts = ramp_fitted(&r, &at)?;
            ramp_valid(&r, &at)?;
        }
        if let Some(max) = n.max_run {
            if !(max > 0.0 && max <= MAX_RAMP_RUN) {
                return Err(fail(
                    codes::INVALID_RAMP,
                    format!(
                        "En uzun kol 0'dan büyük ve en çok {MAX_RAMP_RUN} m olmalı; {max} verildi."
                    ),
                    &format!("{at}.maxRun"),
                ));
            }
            let shape = kentos_formats::arch_elements::core_ramp(&r);
            if let kentos_geometry_core::entity::Shape::Ramp { pts, ramp } = &shape {
                r.pts = arch::ramp_with_landings(pts, ramp, max, n.fit == Some(true))
                    .into_iter()
                    .map(|p| Vec2 { x: p.x, y: p.y })
                    .collect();
            }
            ramp_valid(&r, &at)?;
        }
        crate::walls::level_known(doc, &r.arch, &format!("{at}.arch.level"))?;
        level_bound(doc, &mut r);
        warnings.extend(ramp_warnings(&r, &at));
        made.push((
            at,
            n.attrs.clone(),
            Box::new(move |base| {
                Entity::Ramp(RampEntity {
                    base,
                    ramp: Box::new(r),
                })
            }),
        ));
    }
    finish(
        doc,
        &input.layer_id,
        input.line_weight,
        input.expected_revision.as_deref(),
        made,
        &input.color,
        warnings,
    )
}
