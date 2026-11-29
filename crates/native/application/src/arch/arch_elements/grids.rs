//! Grids and grid systems, straight and radial (arch_elements.rs re-exports it).

use super::*;

/// The grids' checks and objects, with the persistent id each object gets (a system's columns name their grids').
pub(super) fn grids_with_ids(
    doc: &Document,
    input: &GridsCreate,
) -> Result<(Checked, Vec<Uuid>), Stop> {
    let series = input.series.as_ref().map_or(0, |s| s.spacings.len() + 1);
    if input.grids.is_empty()
        && input.series.is_none()
        && input.system.is_none()
        && input.radial.is_none()
    {
        return Err(fail(
            codes::NO_OBJECTS,
            "Yazılacak aks verilmedi. Akslar (grids), bir seri (series), bir aks ağı (system) ya da eğrisel aks ağı (radial) verin."
                .into(),
            "grids",
        ));
    }
    too_many(
        input.grids.len() + series,
        codes::INVALID_GRID,
        "aks",
        "grids",
    )?;
    let mut prev = last_grid_label(doc);
    let mut made: Vec<Made> = Vec::new();
    for (i, n) in input.grids.iter().enumerate() {
        let at = format!("grids[{i}]");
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
                (n.bubble_size, "bubbleSize", "Balon çapı"),
                (n.ends, "ends", "Kesik aksın ucu"),
            ],
            &at,
        )?;
        let g = GridFields {
            pts: n.pts.clone(),
            bulges: n.bulges.clone(),
            label: n.label.clone().unwrap_or_else(|| next_of(&prev)),
            bubbles: n.bubbles.unwrap_or_default(),
            bubble_size: n.bubble_size,
            ends: n.ends,
            arch: n.arch.clone().unwrap_or_default(),
        };
        grid_valid(&g, &at)?;
        crate::walls::level_known(doc, &g.arch, &format!("{at}.arch.level"))?;
        prev = Some(g.label.clone());
        made.push((
            at,
            n.attrs.clone(),
            Box::new(move |base| {
                Entity::Grid(GridEntity {
                    base,
                    grid: Box::new(g),
                })
            }),
        ));
    }
    if let Some(s) = &input.series {
        checks::point(s.from, "Serinin başının", "series.from")?;
        checks::point(s.to, "Serinin sonunun", "series.to")?;
        for (k, d) in s.spacings.iter().enumerate() {
            let path = format!("series.spacings[{k}]");
            checks::finite(*d, "Aralık", "Sonlu bir sayı verin.", &path)?;
            if *d <= 0.0 {
                return Err(fail(
                    codes::INVALID_GRID,
                    format!("Akslar arası {d}; sıfırdan büyük olmalı."),
                    &path,
                ));
            }
        }
        finite_each(
            &[
                (s.bubble_size, "bubbleSize", "Balon çapı"),
                (s.ends, "ends", "Kesik aksın ucu"),
            ],
            "series",
        )?;
        let (dx, dy) = (s.to.x - s.from.x, s.to.y - s.from.y);
        let len = kentos_num::hypot(dx, dy);
        if len == 0.0 {
            return Err(fail(
                codes::INVALID_GRID,
                "Serinin ilk aksının başı ve sonu aynı; aksın bir boyu olmalı.".into(),
                "series.to",
            ));
        }
        let (nx, ny) = match s.side.unwrap_or_default() {
            SeriesSide::Left => (-dy / len, dx / len),
            SeriesSide::Right => (dy / len, -dx / len),
        };
        let arch = s.arch.clone().unwrap_or_default();
        crate::walls::level_known(doc, &arch, "series.arch.level")?;
        let mut offset = 0.0;
        let mut label = s.start.clone().unwrap_or_else(|| next_of(&prev));
        for k in 0..=s.spacings.len() {
            if k > 0 {
                offset += s.spacings[k - 1];
                label = kentos_commands::next_label(&label);
            }
            let shift = |p: Vec2| Vec2 {
                x: p.x + nx * offset,
                y: p.y + ny * offset,
            };
            let g = GridFields {
                pts: vec![shift(s.from), shift(s.to)],
                bulges: None,
                label: label.clone(),
                bubbles: s.bubbles.unwrap_or_default(),
                bubble_size: s.bubble_size,
                ends: s.ends,
                arch: arch.clone(),
            };
            grid_valid(&g, "series")?;
            made.push((
                "series".into(),
                None,
                Box::new(move |base| {
                    Entity::Grid(GridEntity {
                        base,
                        grid: Box::new(g),
                    })
                }),
            ));
        }
    }
    let mut ids: Vec<Uuid> = made.iter().map(|_| Uuid::now_v7()).collect();
    if let Some(s) = &input.system {
        system_made(doc, s, &mut made, &mut ids)?;
    }
    if let Some(r) = &input.radial {
        radial_made(doc, r, &mut made, &mut ids)?;
    }
    let checked = finish(
        doc,
        &input.layer_id,
        input.line_weight,
        input.expected_revision.as_deref(),
        made,
        &input.color,
        Vec::new(),
    )?;
    Ok((checked, ids))
}

/// The positions along an axis of grids `gaps` apart from 0 on, added in order.
pub(super) fn along(gaps: &[f64]) -> Vec<f64> {
    let mut at = 0.0;
    let mut out = Vec::with_capacity(gaps.len() + 1);
    out.push(0.0);
    for d in gaps {
        at += d;
        out.push(at);
    }
    out
}

/// A grid system's grids, those across x then those across y, then its columns row by row, with their ids
/// (docs/adr/0707).
pub(super) fn system_made(
    doc: &Document,
    s: &GridSystem,
    made: &mut Vec<Made>,
    ids: &mut Vec<Uuid>,
) -> Result<(), Stop> {
    checks::point(s.origin, "Aks ağının başlangıcının", "system.origin")?;
    finite_each(
        &[
            (s.angle, "angle", "Açı"),
            (s.extension, "extension", "Uzatma"),
            (s.bubble_size, "bubbleSize", "Balon çapı"),
            (s.ends, "ends", "Kesik aksın ucu"),
        ],
        "system",
    )?;
    for (axis, gaps) in [("x", &s.x), ("y", &s.y)] {
        for (k, d) in gaps.iter().enumerate() {
            let path = format!("system.{axis}[{k}]");
            checks::finite(*d, "Aralık", "Sonlu bir sayı verin.", &path)?;
            if *d <= 0.0 {
                return Err(fail(
                    codes::INVALID_GRID,
                    format!("Akslar arası {d}; sıfırdan büyük olmalı."),
                    &path,
                ));
            }
        }
    }
    if let Some(c) = &s.columns {
        system_columns_finite(c, "system.columns")?;
    }
    let extension = s
        .extension
        .unwrap_or(kentos_commands::DEFAULT_GRID_EXTENSION);
    if extension < 0.0 {
        return Err(fail(
            codes::INVALID_GRID,
            format!("Uzatma {extension}; sıfır ya da daha büyük olmalı."),
            "system.extension",
        ));
    }
    if extension == 0.0 && (s.x.is_empty() || s.y.is_empty()) {
        return Err(fail(
            codes::INVALID_GRID,
            "Bir yönde tek aks varken uzatma sıfır olursa öbür yönün aksları nokta olur; uzatma verin.".into(),
            "system.extension",
        ));
    }
    for (start, path) in [(&s.x_start, "system.xStart"), (&s.y_start, "system.yStart")] {
        if start.as_deref().is_some_and(|t| t.trim().is_empty()) {
            return Err(fail(
                codes::INVALID_GRID,
                "Aksın ilk adı boş; 1, A gibi bir ad verin.".into(),
                path,
            ));
        }
    }
    too_many(
        made.len() + s.x.len() + s.y.len() + 2,
        codes::INVALID_GRID,
        "aks",
        "system",
    )?;
    let info = s.arch.clone().unwrap_or_default();
    crate::walls::level_known(doc, &info, "system.arch.level")?;
    let (xs, ys) = (along(&s.x), along(&s.y));
    let angle = s.angle.unwrap_or(0.0);
    let (cos, sin) = if angle == 0.0 {
        (1.0, 0.0)
    } else {
        (kentos_num::cos(angle), kentos_num::sin(angle))
    };
    let o = s.origin;
    let world = |x: f64, y: f64| Vec2 {
        x: o.x + (x * cos - y * sin),
        y: o.y + (x * sin + y * cos),
    };
    let (x_last, y_last) = (xs[xs.len() - 1], ys[ys.len() - 1]);
    let family = |positions: &[f64], start: &Option<String>, first: &str, across_x: bool| {
        let mut label = start.clone().unwrap_or_else(|| first.to_owned());
        positions
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                if i > 0 {
                    label = kentos_commands::next_label(&label);
                }
                GridFields {
                    pts: if across_x {
                        vec![world(v, -extension), world(v, y_last + extension)]
                    } else {
                        vec![world(-extension, v), world(x_last + extension, v)]
                    },
                    bulges: None,
                    label: label.clone(),
                    bubbles: s.bubbles.unwrap_or_default(),
                    bubble_size: s.bubble_size,
                    ends: s.ends,
                    arch: info.clone(),
                }
            })
            .collect::<Vec<GridFields>>()
    };
    let across_x = family(&xs, &s.x_start, "1", true);
    let across_y = family(&ys, &s.y_start, "A", false);
    let mut grid_ids: Vec<Uuid> = Vec::with_capacity(across_x.len() + across_y.len());
    for g in across_x.iter().chain(&across_y) {
        grid_valid(g, "system")?;
        let g = g.clone();
        made.push((
            "system".into(),
            None,
            Box::new(move |base| {
                Entity::Grid(GridEntity {
                    base,
                    grid: Box::new(g),
                })
            }),
        ));
        let id = Uuid::now_v7();
        grid_ids.push(id);
        ids.push(id);
    }
    let Some(c) = &s.columns else {
        return Ok(());
    };
    too_many(
        across_x.len() * across_y.len(),
        codes::INVALID_COLUMN,
        "kolon",
        "system.columns",
    )?;
    let edges_x: Vec<_> = across_x.iter().map(arch_follow::grid_edge).collect();
    let edges_y: Vec<_> = across_y.iter().map(arch_follow::grid_edge).collect();
    let mut tag = c.tag_start.clone();
    for (j, gy) in across_y.iter().enumerate() {
        for (i, gx) in across_x.iter().enumerate() {
            let (Some(ex), Some(ey)) = (&edges_x[i], &edges_y[j]) else {
                continue;
            };
            let Some(p) = arch::grid_crossings(ex, ey).into_iter().next() else {
                continue;
            };
            let own_tag = tag.clone();
            if let Some(t) = &tag {
                tag = Some(kentos_commands::next_label(t));
            }
            let column = ColumnFields {
                at: Vec2 { x: p.x, y: p.y },
                shape: c.shape.unwrap_or_default(),
                width: c.width,
                depth: c.depth,
                legs: c.legs,
                rotation: c.rotation.unwrap_or(angle),
                anchor: c.anchor.unwrap_or_default(),
                kind: c.kind.clone(),
                tag: own_tag,
                fill: c.fill.unwrap_or(false),
                material: None,
                grids: Some(vec![
                    grid_ids[i].to_string(),
                    grid_ids[across_x.len() + j].to_string(),
                ]),
                place: Some(arch_follow::place_of(&gx.label, &gy.label)),
                broken: None,
                height: None,
                member: None,
                arch: info.clone(),
            };
            column_valid(&column, "system.columns")?;
            made.push((
                "system.columns".into(),
                None,
                Box::new(move |base| {
                    Entity::Column(ColumnEntity {
                        base,
                        column: Box::new(column),
                    })
                }),
            ));
            ids.push(Uuid::now_v7());
        }
    }
    Ok(())
}

/// A system's columns' numbers: finite.
pub(super) fn system_columns_finite(c: &SystemColumns, path: &str) -> Result<(), Stop> {
    finite_each(
        &[
            (Some(c.width), "width", "En"),
            (c.depth, "depth", "Boy"),
            (c.legs.map(|l| l[0]), "legs[0]", "L kolonun kolu"),
            (c.legs.map(|l| l[1]), "legs[1]", "L kolonun kolu"),
            (c.rotation, "rotation", "Dönüş"),
        ],
        path,
    )
}

/// The gaps of a radial system's `field`: finite, `positive` above 0 else not 0 and one way.
pub(super) fn radial_gaps(gaps: &[f64], field: &str, positive: bool) -> Result<(), Stop> {
    for (k, d) in gaps.iter().enumerate() {
        let path = format!("radial.{field}[{k}]");
        checks::finite(*d, "Aralık", "Sonlu bir sayı verin.", &path)?;
        if positive && *d <= 0.0 {
            return Err(fail(
                codes::INVALID_GRID,
                format!("Yaylar arası {d}; sıfırdan büyük olmalı."),
                &path,
            ));
        }
        if !positive && (*d == 0.0 || (k > 0 && (*d > 0.0) != (gaps[0] > 0.0))) {
            return Err(fail(
                codes::INVALID_GRID,
                "Radyal akslar arası açılar sıfır olmaz ve hepsi aynı yöne döner.".into(),
                &path,
            ));
        }
    }
    Ok(())
}

/// A curved grid system's radial grids, then its arcs, then its columns arc by arc, with their ids (docs/adr/0725 §1).
pub(super) fn radial_made(
    doc: &Document,
    r: &RadialGridSystem,
    made: &mut Vec<Made>,
    ids: &mut Vec<Uuid>,
) -> Result<(), Stop> {
    use kentos_num::{PI, cos, sin, tan};
    checks::point(r.center, "Eğrisel aks ağının merkezinin", "radial.center")?;
    finite_each(
        &[
            (r.angle, "angle", "Açı"),
            (Some(r.radius), "radius", "Yarıçap"),
            (r.extension, "extension", "Uzatma"),
            (r.bubble_size, "bubbleSize", "Balon çapı"),
            (r.ends, "ends", "Kesik aksın ucu"),
        ],
        "radial",
    )?;
    radial_gaps(&r.turns, "turns", false)?;
    radial_gaps(&r.rings, "rings", true)?;
    if let Some(c) = &r.columns {
        system_columns_finite(c, "radial.columns")?;
    }
    if r.radius <= 0.0 {
        return Err(fail(
            codes::INVALID_GRID,
            format!("İlk yayın yarıçapı {}; sıfırdan büyük olmalı.", r.radius),
            "radial.radius",
        ));
    }
    let turned: f64 = r.turns.iter().map(|t| t.abs()).sum();
    if turned >= 2.0 * PI {
        return Err(fail(
            codes::INVALID_GRID,
            "Radyal akslar arası açılar toplamı tam turdan (360°) küçük olmalı.".into(),
            "radial.turns",
        ));
    }
    let extension = r
        .extension
        .unwrap_or(kentos_commands::DEFAULT_GRID_EXTENSION);
    if extension < 0.0 {
        return Err(fail(
            codes::INVALID_GRID,
            format!("Uzatma {extension}; sıfır ya da daha büyük olmalı."),
            "radial.extension",
        ));
    }
    if extension == 0.0 && (r.turns.is_empty() || r.rings.is_empty()) {
        return Err(fail(
            codes::INVALID_GRID,
            "Tek radyal aks ya da tek yay varken uzatma sıfır olursa öbür akslar nokta olur; uzatma verin.".into(),
            "radial.extension",
        ));
    }
    for (start, path) in [
        (&r.radial_start, "radial.radialStart"),
        (&r.arc_start, "radial.arcStart"),
    ] {
        if start.as_deref().is_some_and(|t| t.trim().is_empty()) {
            return Err(fail(
                codes::INVALID_GRID,
                "Aksın ilk adı boş; 1, A gibi bir ad verin.".into(),
                path,
            ));
        }
    }
    too_many(
        made.len() + r.turns.len() + r.rings.len() + 2,
        codes::INVALID_GRID,
        "aks",
        "radial",
    )?;
    let info = r.arch.clone().unwrap_or_default();
    crate::walls::level_known(doc, &info, "radial.arch.level")?;
    let sign = if r.turns.first().is_some_and(|t| *t < 0.0) {
        -1.0
    } else {
        1.0
    };
    let first = r.angle.unwrap_or(0.0);
    let mut angles = vec![first];
    for t in &r.turns {
        angles.push(angles[angles.len() - 1] + t);
    }
    let mut radii = vec![r.radius];
    for d in &r.rings {
        radii.push(radii[radii.len() - 1] + d);
    }
    let c = r.center;
    let at = |radius: f64, a: f64| Vec2 {
        x: c.x + radius * cos(a),
        y: c.y + radius * sin(a),
    };
    let (inner, outer) = (
        (r.radius - extension).max(0.0),
        radii[radii.len() - 1] + extension,
    );
    let last = angles[angles.len() - 1];
    // An arc's reach past the outermost radial grids, as an angle: never more than a quarter of the turn left.
    let room = (2.0 * PI - turned) / 4.0;
    let grid = |pts: Vec<Vec2>, bulges: Option<Vec<f64>>, label: String| GridFields {
        pts,
        bulges,
        label,
        bubbles: r.bubbles.unwrap_or_default(),
        bubble_size: r.bubble_size,
        ends: r.ends,
        arch: info.clone(),
    };
    let mut label = r.radial_start.clone().unwrap_or_else(|| "1".to_owned());
    let mut radial = Vec::with_capacity(angles.len());
    for (i, &a) in angles.iter().enumerate() {
        if i > 0 {
            label = kentos_commands::next_label(&label);
        }
        radial.push(grid(vec![at(inner, a), at(outer, a)], None, label.clone()));
    }
    let mut label = r.arc_start.clone().unwrap_or_else(|| "A".to_owned());
    let mut arcs = Vec::with_capacity(radii.len());
    for (k, &radius) in radii.iter().enumerate() {
        if k > 0 {
            label = kentos_commands::next_label(&label);
        }
        let reach = (extension / radius).min(room);
        let (from, to) = (first - sign * reach, last + sign * reach);
        arcs.push(grid(
            vec![at(radius, from), at(radius, to)],
            Some(vec![tan((to - from) / 4.0), 0.0]),
            label.clone(),
        ));
    }
    let mut grid_ids: Vec<Uuid> = Vec::with_capacity(radial.len() + arcs.len());
    for g in radial.iter().chain(&arcs) {
        grid_valid(g, "radial")?;
        let g = g.clone();
        made.push((
            "radial".into(),
            None,
            Box::new(move |base| {
                Entity::Grid(GridEntity {
                    base,
                    grid: Box::new(g),
                })
            }),
        ));
        let id = Uuid::now_v7();
        grid_ids.push(id);
        ids.push(id);
    }
    let Some(cols) = &r.columns else {
        return Ok(());
    };
    too_many(
        radial.len() * arcs.len(),
        codes::INVALID_COLUMN,
        "kolon",
        "radial.columns",
    )?;
    let mut tag = cols.tag_start.clone();
    for (k, ga) in arcs.iter().enumerate() {
        for (i, gr) in radial.iter().enumerate() {
            let own_tag = tag.clone();
            if let Some(t) = &tag {
                tag = Some(kentos_commands::next_label(t));
            }
            let column = ColumnFields {
                at: at(radii[k], angles[i]),
                shape: cols.shape.unwrap_or_default(),
                width: cols.width,
                depth: cols.depth,
                legs: cols.legs,
                rotation: angles[i] + cols.rotation.unwrap_or(0.0),
                anchor: cols.anchor.unwrap_or_default(),
                kind: cols.kind.clone(),
                tag: own_tag,
                fill: cols.fill.unwrap_or(false),
                material: None,
                grids: Some(vec![
                    grid_ids[i].to_string(),
                    grid_ids[radial.len() + k].to_string(),
                ]),
                place: Some(arch_follow::place_of(&gr.label, &ga.label)),
                broken: None,
                height: None,
                member: None,
                arch: info.clone(),
            };
            column_valid(&column, "radial.columns")?;
            made.push((
                "radial.columns".into(),
                None,
                Box::new(move |base| {
                    Entity::Column(ColumnEntity {
                        base,
                        column: Box::new(column),
                    })
                }),
            ));
            ids.push(Uuid::now_v7());
        }
    }
    Ok(())
}
