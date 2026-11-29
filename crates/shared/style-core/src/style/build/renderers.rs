//! The thematic renderers built into a layer's program (build.rs re-exports it).

use super::*;

// ── Thematic renderers (docs/adr/0213) ─────────────────────────────────

/// A colour as the batches take it: `#RRGGBB` (or with alpha), a theme name, else the drawing's ink.
pub(super) fn color_of(c: &str) -> String {
    match thematic::parse_rgba(c) {
        Some(rgba) => thematic::hex(rgba),
        None if ["ink", "paper", "fg", "fg-dim"]
            .iter()
            .any(|t| c.eq_ignore_ascii_case(t)) =>
        {
            c.to_ascii_lowercase()
        }
        None => "ink".to_owned(),
    }
}

/// A filled, unframed circle (a dot, the default cluster).
pub(super) fn disc(
    color: String,
    size: f64,
    unit: PrimUnit,
    level: f64,
    stroke: Option<(String, f64)>,
) -> MarkerStyle {
    let (stroke, stroke_width) = match stroke {
        Some((c, w)) => (Some(c), w),
        None => (None, 0.0),
    };
    MarkerStyle {
        look: Look::Shape {
            shape: "circle".into(),
            size,
            height: size,
            fill: Some(color),
            stroke,
            stroke_width,
            params: [0.0, 12.0, std::f64::consts::PI, 0.2],
        },
        common: Common {
            unit,
            opacity: 1.0,
            offset: [0.0, 0.0],
            anchor: "center".into(),
            rotation: 0.0,
            level,
        },
    }
}

/// An object's areas, each its rings.
pub(super) fn areas_of(parts: &[Geom]) -> Vec<&[Vec<Vec2>]> {
    let mut out = Vec::new();
    for g in parts {
        match g {
            Geom::Fill(rings) => out.push(rings.as_slice()),
            Geom::Fills(list) => out.extend(list.iter().map(Vec::as_slice)),
            _ => {}
        }
    }
    out
}

/// Nokta yoğunluğu (§2.4): every value's dots inside the object's areas.
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_dots(
    parts: &[Geom],
    fields: &[Field],
    dot_value: f64,
    dot_size: f64,
    unit: Unit,
    seed: u64,
    values: &RowValues<'_, '_>,
    env: &Env<'_>,
    sink: &mut BatchSink,
    cx: &mut Cx,
) {
    let areas = areas_of(parts);
    if areas.is_empty() {
        return;
    }
    let Some(inside) = dots::Inside::new(&areas) else {
        return;
    };
    let area = dots::rings_hash(&areas);
    let (size, size_unit) = to_drawn(dot_size, unit, env);
    sink.set_scale(Scale::default());
    let mut pts = Vec::new();
    for (k, f) in fields.iter().enumerate() {
        let n = dots::count_of(f.expr.and_then(|e| values.number(e)), dot_value) as u64;
        if n == 0 {
            continue;
        }
        let take = n.min(cx.dots_left);
        if take < n {
            sink.drop_dots(n - take);
        }
        if take == 0 {
            continue;
        }
        cx.dots_left -= take;
        pts.clear();
        dots::dots(
            &inside,
            take as usize,
            dots::seed_of(seed, area, k),
            &mut pts,
        );
        let style = disc(
            color_of(&f.color),
            size,
            size_unit,
            LEVEL_MARKER + 600.0 + k as f64 / 64.0,
            None,
        );
        for p in &pts {
            sink.marker(&style, *p, 0.0);
        }
    }
}

/// A chart renderer's settings (§2.5).
pub(super) struct Chart<'a> {
    pub(super) kind: ChartKind,
    pub(super) fields: &'a [Field],
    pub(super) size: f64,
    pub(super) unit: Unit,
    pub(super) size_by: Option<super::super::model::SizeBy>,
    pub(super) max_value: f64,
    pub(super) bar_width: Option<f64>,
    pub(super) outline: Option<&'a (String, f64)>,
}

/// Where a chart sits: a point, an area's inside point (its largest part's), a line's middle.
pub(super) fn chart_place(parts: &[Geom]) -> Option<Vec2> {
    match parts.first()? {
        Geom::Marker(p) => Some(*p),
        Geom::Fill(rings) => interior_point(rings),
        Geom::Fills(list) => {
            let largest = list.iter().max_by(|a, b| {
                let area = |r: &Vec<Vec<Vec2>>| {
                    r.first().map_or(0.0, |o| {
                        kentos_geometry_core::geometry::signed_area(o).abs()
                    })
                };
                area(a).total_cmp(&area(b))
            })?;
            interior_point(largest)
        }
        Geom::Line(paths) => line_middle(paths),
    }
}

/// Grafik (§2.5): the object's pie or bars at its place, over its background.
pub(super) fn draw_chart(
    parts: &[Geom],
    chart: &Chart<'_>,
    values: &RowValues<'_, '_>,
    env: &Env<'_>,
    sink: &mut BatchSink,
    cx: &mut Cx,
) {
    let Some(place) = chart_place(parts) else {
        return;
    };
    let vals: Vec<f64> = chart
        .fields
        .iter()
        .map(|f| {
            f.expr
                .and_then(|e| values.number(e))
                .filter(|v| v.is_finite())
                .unwrap_or(0.0)
        })
        .collect();
    let world = |v: f64| match chart.unit {
        Unit::Px => cx.px_world(v, env),
        _ => to_world(v, chart.unit, env),
    };
    let pieces = match chart.kind {
        ChartKind::Pie => {
            let total: f64 = vals.iter().filter(|v| **v > 0.0).sum();
            let d = match chart.size_by {
                Some(b) => thematic::size_at(
                    thematic::share(total, b.min_value, b.max_value),
                    b.min_size,
                    b.max_size,
                    0.5,
                ),
                None => chart.size,
            };
            charts::pie(place, world(d), &vals)
        }
        ChartKind::Bar | ChartKind::Stacked => {
            let width = chart.bar_width.unwrap_or(chart.size / 4.0);
            let vals: Vec<f64> = if chart.kind == ChartKind::Stacked {
                vals.iter().map(|v| maximum(*v, 0.0)).collect()
            } else {
                vals
            };
            charts::bars(
                chart.kind,
                place,
                world(chart.size),
                world(width),
                chart.max_value,
                &vals,
            )
        }
    };
    if pieces.is_empty() {
        return;
    }
    sink.set_scale(Scale::default());
    for p in &pieces {
        let color = chart
            .fields
            .get(p.field)
            .map_or_else(|| "ink".to_owned(), |f| color_of(&f.color));
        let paint = FillPaint::Solid {
            color,
            opacity: 1.0,
            level: LEVEL_MARKER + 800.0 + p.field as f64 / 64.0,
        };
        // A pie's slice (or its whole circle) is star-shaped from its first point: fanned from it.
        if chart.kind == ChartKind::Pie {
            sink.fan(&paint, &p.ring);
        } else {
            sink.fill(&paint, std::slice::from_ref(&p.ring));
        }
    }
    if let Some((color, width)) = chart.outline
        && *width > 0.0
    {
        let (w, unit) = to_drawn(*width, chart.unit, env);
        let style = StrokeStyle {
            color: color_of(color),
            opacity: 1.0,
            width: w,
            unit,
            dash: None,
            dash_offset: 0.0,
            line_type_loss: None,
            cap: "butt".into(),
            join: "round".into(),
            blur: 0.0,
            level: LEVEL_MARKER + 900.0,
            ground: chart.unit == super::super::model::Unit::M && unit == PrimUnit::World,
        };
        for p in &pieces {
            sink.stroke(&style, &p.ring, true);
        }
    }
}

/// A point a cluster or a displacement takes: where, which object, its set and its colour.
#[derive(Clone, Copy)]
pub(super) struct Taken1 {
    pub(super) at: Vec2,
    pub(super) i: usize,
    pub(super) a: i32,
    pub(super) simple: i32,
    pub(super) color: i32,
}

/// What a whole-layer renderer took from the objects.
#[derive(Default)]
pub(super) struct Taken {
    pub(super) points: Vec<Taken1>,
    pub(super) weights: Vec<f64>,
    pub(super) areas: Vec<(Vec<Vec<Vec2>>, usize)>,
}

/// An object a whole-layer renderer draws together with the others: its
/// points (a heat map, a cluster, a displacement) or its areas (Ters alan);
/// the rest of it is drawn by the renderer of single objects.
#[allow(clippy::too_many_arguments)]
pub(super) fn take(
    r: &Renderer,
    shape: &Shape,
    [a, simple, color]: [i32; 3],
    i: usize,
    program: &Program,
    values: &RowValues<'_, '_>,
    env: &Env<'_>,
    clip: Option<&Bounds>,
    buf: &mut Vec<f64>,
    sink: &mut BatchSink,
    cx: &mut Cx,
    taken: &mut Taken,
) {
    let parts = output_parts(shape, clip, buf, env, cx);
    let mut one = |g: Geom| {
        match (r, g) {
            (Renderer::Heatmap { weight, .. }, Geom::Marker(at)) => {
                // A weight that is no number counts once; one below zero not at all (§2.6).
                let w = match weight.and_then(|e| values.number(e)) {
                    Some(v) if v >= 0.0 => v,
                    Some(_) => 0.0,
                    None => 1.0,
                };
                taken.points.push(Taken1 {
                    at,
                    i,
                    a,
                    simple,
                    color,
                });
                taken.weights.push(w);
            }
            (Renderer::Cluster { .. } | Renderer::Displacement { .. }, Geom::Marker(at)) => {
                taken.points.push(Taken1 {
                    at,
                    i,
                    a,
                    simple,
                    color,
                });
            }
            (Renderer::Cluster { .. } | Renderer::Displacement { .. }, g) => {
                draw_part(
                    &g,
                    [MODE_RENDERER, a, simple],
                    program,
                    values,
                    env,
                    sink,
                    cx,
                );
            }
            (Renderer::Inverted { .. }, Geom::Fill(rings)) => taken.areas.push((rings, i)),
            (Renderer::Inverted { .. }, Geom::Fills(list)) => {
                taken.areas.extend(list.into_iter().map(|rings| (rings, i)));
            }
            _ => {}
        }
    };
    // A single point (a heat map's, a cluster's, a spread's usual object): its place as its record
    // gives it (`drawn` never clips a point), without writing one.
    if let Shape::Point { p, parts: None, .. } = shape {
        one(Geom::Marker(*p));
        return;
    }
    for g in parts {
        one(g);
    }
}

/// A marker symbol's size on the screen, px: its largest layer's (paper mm
/// at the plot scale through the view's scale, or screen mm when symbols
/// keep their size on the screen; metres through the view's scale).
pub(super) fn marker_px(symbol: &Symbol, env: &Env<'_>, cx: &Cx) -> f64 {
    let ppm = cx.px_per_m;
    symbol
        .layers
        .iter()
        .filter_map(|l| match l {
            Layer::Marker(m) => {
                let v = match &m.size {
                    Some(Dd::Fixed(x)) => *x,
                    Some(Dd::Expr { fallback, .. }) => fallback.unwrap_or(2.0),
                    None => 2.0,
                };
                Some(match m.base.unit {
                    Unit::Px => v,
                    Unit::Mm if env.screen || ppm.is_none() => v / MM_PER_PX,
                    Unit::Mm => v / 1000.0 * env.plot_scale * ppm.unwrap_or(0.0),
                    Unit::M => v * ppm.unwrap_or(0.0),
                })
            }
            _ => None,
        })
        .fold(0.0, maximum)
}

/// The marker symbol an object's point draws with: its renderer's (or a
/// wrapper's inner one), else the layer's simple look.
pub(super) fn marker_of<'p>(
    program: &'p Program,
    values: &RowValues<'_, '_>,
    simple: i32,
) -> Option<&'p Symbol> {
    let from_renderer = match program.renderer.as_ref() {
        Some(
            Renderer::Cluster { inner: Some(r), .. }
            | Renderer::Displacement { inner: Some(r), .. },
        ) => resolve_renderer(r, values)
            .into_iter()
            .find_map(|x| program.symbol(x.symbols.marker.as_ref())),
        _ => None,
    };
    from_renderer.or_else(|| {
        usize::try_from(simple)
            .ok()
            .and_then(|k| program.sets.get(k))
            .and_then(|s| program.symbol(s.marker.as_ref()))
    })
}

/// A circle of `r` metres round `c`, as a closed path of 72 points.
pub(super) fn circle_path(c: Vec2, r: f64) -> Vec<Vec2> {
    (0..72)
        .map(|k| {
            let a = std::f64::consts::TAU * k as f64 / 72.0;
            Vec2::new(c.x + r * kentos_num::cos(a), c.y + r * kentos_num::sin(a))
        })
        .collect()
}

/// The whole-layer renderers' drawing once every object was seen (§2.6–§2.9).
#[allow(clippy::too_many_arguments)]
pub(super) fn draw_whole(
    r: &Renderer,
    taken: &Taken,
    program: &Program,
    table: &Table<'_>,
    env: &Env<'_>,
    clip: Option<&Bounds>,
    frame: Option<ViewFrame<'_>>,
    sink: &mut BatchSink,
    cx: &mut Cx,
) {
    let values_of = |i: usize| RowValues { program, table, i };
    let distance = |v: f64, unit: Unit, cx: &Cx| match unit {
        Unit::M => v,
        _ => cx.px_world(v, env),
    };
    match r {
        Renderer::Heatmap {
            radius,
            unit,
            max,
            ramp,
            quality,
            opacity,
            ..
        } => {
            let (Some(f), Some(b)) = (frame, clip) else {
                return;
            };
            let Some(grid) = heat::Grid::over(b, f.px_per_m, *quality) else {
                return;
            };
            let radius_px = match unit {
                Unit::M => radius * f.px_per_m,
                _ => *radius,
            };
            let cells = kentos_num::round_half_up(radius_px / f64::from(*quality));
            let r_cells = if cells.is_finite() {
                maximum(cells, 1.0) as i64
            } else {
                1
            };
            let points: Vec<(Vec2, f64)> = taken
                .points
                .iter()
                .zip(&taken.weights)
                .map(|(p, w)| (p.at, *w))
                .collect();
            let v = heat::values(&grid, &points, r_cells);
            let top = max.unwrap_or_else(|| heat::largest(&v));
            let rgba = heat::colors(&v, top, &heat::table(ramp, *opacity));
            let (w, h) = (
                grid.width as f64 * grid.cell,
                grid.height as f64 * grid.cell,
            );
            let (x0, y0) = (grid.min_x, grid.max_y - h);
            sink.picture(Picture {
                key: f.picture.to_owned(),
                width: grid.width as u32,
                height: grid.height as u32,
                rgba,
            });
            sink.set_scale(Scale::default());
            sink.fill(
                &FillPaint::Image {
                    image: f.picture.to_owned(),
                    corner: [x0, y0],
                    size: [w, h],
                    angle: 0.0,
                    mirror: false,
                    opacity: 1.0,
                    level: LEVEL_FILL,
                },
                &[vec![
                    Vec2::new(x0, y0),
                    Vec2::new(x0 + w, y0),
                    Vec2::new(x0 + w, y0 + h),
                    Vec2::new(x0, y0 + h),
                ]],
            );
        }
        Renderer::Cluster {
            distance: d,
            unit,
            symbol,
            count,
            grow,
            ..
        } => {
            let at: Vec<Vec2> = taken.points.iter().map(|p| p.at).collect();
            for g in groups::group(&at, distance(*d, *unit, cx)) {
                let first = taken.points[g.members[0]];
                let values = values_of(first.i);
                if g.members.len() == 1 {
                    draw_part(
                        &Geom::Marker(first.at),
                        [MODE_RENDERER, first.a, first.simple],
                        program,
                        &values,
                        env,
                        sink,
                        cx,
                    );
                    continue;
                }
                let n = g.members.len();
                let c = g.centre();
                let k = if *grow { groups::growth(n) } else { 1.0 };
                sink.set_scale(Scale::default());
                // The count's height: 0.45 of the symbol's size, in its unit.
                let (text_size, text_unit) = match program.symbol(symbol.as_ref()) {
                    Some(sym) => {
                        let px = marker_px(sym, env, cx);
                        let sym = if k == 1.0 {
                            sym
                        } else {
                            cx.patches.of(
                                sym,
                                Patch::Size {
                                    size: px * k,
                                    unit: Unit::Px,
                                    step: kentos_num::round_half_up(k * 100.0) as u8,
                                },
                            )
                        };
                        compile_symbol(
                            sym,
                            &Geom::Marker(c),
                            &values,
                            env,
                            sink,
                            LEVEL_MARKER + 700.0,
                        );
                        (0.45 * px * k, PrimUnit::Px)
                    }
                    None => {
                        let ink = usize::try_from(first.color)
                            .ok()
                            .and_then(|k| program.colors.get(k))
                            .cloned()
                            .unwrap_or_else(|| "ink".to_owned());
                        let size = 24.0 * k;
                        sink.marker(
                            &disc(
                                ink,
                                size,
                                PrimUnit::Px,
                                LEVEL_MARKER + 700.0,
                                Some(("#FFFFFF".to_owned(), 1.5)),
                            ),
                            c,
                            0.0,
                        );
                        (0.45 * size, PrimUnit::Px)
                    }
                };
                if *count {
                    sink.marker(
                        &MarkerStyle {
                            look: Look::Text {
                                text: n.to_string(),
                                size: text_size,
                                font: "ui".into(),
                                weight: 700.0,
                                italic: false,
                                color: "#FFFFFF".into(),
                                halo: None,
                            },
                            common: Common {
                                unit: text_unit,
                                opacity: 1.0,
                                offset: [0.0, 0.0],
                                anchor: "center".into(),
                                rotation: 0.0,
                                level: LEVEL_MARKER + 701.0,
                            },
                        },
                        c,
                        0.0,
                    );
                }
            }
        }
        Renderer::Displacement {
            tolerance,
            unit,
            placement,
            spacing,
            center,
            circle,
            ..
        } => {
            let at: Vec<Vec2> = taken.points.iter().map(|p| p.at).collect();
            let centre_symbol = program.symbol(center.as_ref());
            for g in groups::group(&at, distance(*tolerance, *unit, cx)) {
                if g.members.len() == 1 {
                    let p = taken.points[g.members[0]];
                    draw_part(
                        &Geom::Marker(p.at),
                        [MODE_RENDERER, p.a, p.simple],
                        program,
                        &values_of(p.i),
                        env,
                        sink,
                        cx,
                    );
                    continue;
                }
                let c = g.centre();
                // The largest symbol's diagonal (at least 4 px) and the centre symbol's.
                let s = g
                    .members
                    .iter()
                    .map(|&m| {
                        let p = taken.points[m];
                        marker_of(program, &values_of(p.i), p.simple)
                            .map_or(0.0, |sym| marker_px(sym, env, cx))
                    })
                    .fold(0.0, maximum)
                    * std::f64::consts::SQRT_2;
                let s = maximum(s, 4.0);
                let csize = centre_symbol.map_or(0.0, |sym| {
                    marker_px(sym, env, cx) * std::f64::consts::SQRT_2
                });
                let (offsets, rings) =
                    groups::displaced(*placement, g.members.len(), s, csize, *spacing);
                sink.set_scale(Scale::default());
                if let Some((color, width)) = circle
                    && *placement != Placement::Grid
                    && *width > 0.0
                {
                    let style = StrokeStyle {
                        color: color_of(color),
                        opacity: 1.0,
                        width: *width,
                        unit: PrimUnit::Px,
                        dash: None,
                        dash_offset: 0.0,
                        line_type_loss: None,
                        cap: "butt".into(),
                        join: "round".into(),
                        blur: 0.0,
                        level: LEVEL_MARKER - 10.0,
                        ground: false,
                    };
                    for r in rings {
                        sink.stroke(&style, &circle_path(c, cx.px_world(r, env)), true);
                    }
                }
                let first = taken.points[g.members[0]];
                if let Some(sym) = centre_symbol {
                    compile_symbol(
                        sym,
                        &Geom::Marker(c),
                        &values_of(first.i),
                        env,
                        sink,
                        LEVEL_MARKER,
                    );
                }
                for (k, &m) in g.members.iter().enumerate() {
                    let p = taken.points[m];
                    let off = offsets.get(k).copied().unwrap_or(Vec2::new(0.0, 0.0));
                    let at =
                        Vec2::new(c.x + cx.px_world(off.x, env), c.y + cx.px_world(off.y, env));
                    draw_part(
                        &Geom::Marker(at),
                        [MODE_RENDERER, p.a, p.simple],
                        program,
                        &values_of(p.i),
                        env,
                        sink,
                        cx,
                    );
                }
            }
        }
        Renderer::Inverted { symbols, merge } => {
            let Some(fill) = program.symbol(symbols.fill.as_ref()) else {
                return;
            };
            let areas: Vec<&[Vec<Vec2>]> = taken.areas.iter().map(|(r, _)| r.as_slice()).collect();
            // The box: the build's, else the areas' own and a tenth round it (previews).
            let b = match clip {
                Some(b) => *b,
                None => {
                    let mut b = kentos_geometry_core::geometry::empty_bounds();
                    for rings in &areas {
                        for ring in rings.iter() {
                            for p in ring {
                                kentos_geometry_core::geometry::extend_bounds(&mut b, *p, 0.0);
                            }
                        }
                    }
                    if !(b.max_x > b.min_x && b.max_y > b.min_y) {
                        return;
                    }
                    let m = 0.1 * maximum(b.max_x - b.min_x, b.max_y - b.min_y);
                    Bounds {
                        min_x: b.min_x - m,
                        min_y: b.min_y - m,
                        max_x: b.max_x + m,
                        max_y: b.max_y + m,
                    }
                }
            };
            let rule = if *merge {
                inverted::Rule::NonZero
            } else {
                inverted::Rule::EvenOdd
            };
            // The fill's paints on the region (a gradient as its first colour: each piece would
            // have its own), its lines on the areas' rings only.
            let fills = Symbol {
                kind: SymbolType::Fill,
                layers: fill
                    .layers
                    .iter()
                    .filter_map(|l| match l {
                        Layer::SimpleFill { .. }
                        | Layer::HatchFill(_)
                        | Layer::PatternFill(_)
                        | Layer::ImageFill { .. } => Some(l.clone()),
                        Layer::GradientFill(g) => Some(Layer::SimpleFill {
                            base: g.base.clone(),
                            color: g.color.clone(),
                        }),
                        _ => None,
                    })
                    .collect(),
            };
            let edges = Symbol {
                kind: SymbolType::Fill,
                layers: fill
                    .layers
                    .iter()
                    .filter(|l| matches!(l, Layer::SimpleLine(_) | Layer::MarkerLine(_)))
                    .cloned()
                    .collect(),
            };
            let values = values_of(taken.areas.first().map_or(0, |(_, i)| *i));
            sink.set_scale(Scale::default());
            if !fills.layers.is_empty() {
                for t in inverted::region(&b, &areas, rule) {
                    compile_symbol(
                        &fills,
                        &Geom::Fill(vec![t.to_vec()]),
                        &values,
                        env,
                        sink,
                        LEVEL_FILL,
                    );
                }
            }
            if !edges.layers.is_empty() {
                for (rings, i) in &taken.areas {
                    compile_symbol(
                        &edges,
                        &Geom::Fill(rings.clone()),
                        &values_of(*i),
                        env,
                        sink,
                        LEVEL_FILL,
                    );
                }
            }
        }
        _ => {}
    }
}
