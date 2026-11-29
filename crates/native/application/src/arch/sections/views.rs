//! A section's or an elevation's view drawn (sections.rs re-exports it).

use super::*;

/// [`draw`] of a view (docs/adr/8043): an elevation's title names its facade, what is seen under the graded ground is
/// dashed (Mimarlar Odası: "zemin altında kalan yapı kısımlarının dış hatları kesik çizgilerle"), no room is named.
pub fn draw_view(doc: &Document, m: &Model, frame: &Frame, view: &View) -> Drawn {
    let elevation = matches!(view, View::Elevation(_));
    let s = sec::section(frame, &m.solids);
    let mut out = Out {
        entities: Vec::new(),
        layers: BTreeSet::new(),
    };
    let plot = scale_of(doc);
    let text = text_at(plot);
    let title_height = 2.0 * text;
    // What is cut: hatches by material and fill, outlines by material (ISO 128-3 7.2).
    let mut outlines: BTreeMap<String, (Look, Vec<kentos_geometry_core::geom::arrangement::Area>)> =
        BTreeMap::new();
    let mut fills: BTreeMap<
        (String, String),
        (Look, Vec<kentos_geometry_core::geom::arrangement::Area>),
    > = BTreeMap::new();
    // TS 5319's insulation fitted to each cut layer (docs/adr/8014, 8071 §8): one zigzag between its two long sides, as
    // a wall's in plan; the library's rows, tiled at 2 mm, break into pieces in a thinner or a sloping band.
    let least = kentos_geometry_core::geom::wall::ZIGZAG_MIN_MM * plot / 1000.0;
    let mut zigzags: Vec<(String, Option<String>, Vec<P>)> = Vec::new();
    for c in &s.cut {
        let look = &m.looks[c.solid];
        let area = area_of(&c.ring);
        outlines
            .entry(look.key.clone())
            .or_insert_with(|| (look.clone(), Vec::new()))
            .1
            .push(area.clone());
        if let Some(f) = look.fill.as_ref().filter(|f| {
            f.pattern
                .eq_ignore_ascii_case(kentos_geometry_core::geom::wall::FITTED_INSULATION)
        }) {
            for line in kentos_geometry_core::geom::zigzag::fitted(&c.ring, least) {
                zigzags.push((format!("{}-T", look.layer), f.color.clone(), line));
            }
        } else if let Some(f) = &look.fill {
            let k = format!(
                "{}|{}|{}|{}",
                f.pattern,
                f.scale,
                f.angle,
                f.color.clone().unwrap_or_default()
            );
            fills
                .entry((look.key.clone(), k))
                .or_insert_with(|| (look.clone(), Vec::new()))
                .1
                .push(area);
        }
    }
    for (look, areas) in fills.values() {
        let Some(f) = &look.fill else { continue };
        let Some(pattern) =
            kentos_geometry_core::geom::wall::component_hatch(&f.pattern, f.scale, f.angle, plot)
                .and_then(crate::geometry::contract_pattern)
        else {
            continue;
        };
        for a in kentos_geometry_core::geom::region::union_areas(areas) {
            let ring: Vec<Value> = a
                .outer
                .pts
                .iter()
                .map(|q| json!({"x": q.x, "y": q.y}))
                .collect();
            let holes: Vec<Vec<Value>> = a
                .holes
                .iter()
                .map(|h| h.pts.iter().map(|q| json!({"x": q.x, "y": q.y})).collect())
                .collect();
            let mut v =
                json!({"kind": "hatch", "ring": ring, "pattern": pattern, "lineWeight": HATCH});
            if !holes.is_empty() {
                v["holes"] = json!(holes);
            }
            if let Some(c) = &f.color {
                v["color"] = json!(c);
            }
            out.put(&format!("{}-T", look.layer), v);
        }
    }
    for (layer, color, line) in &zigzags {
        let pts: Vec<Value> = line.iter().map(|q| json!({"x": q.x, "y": q.y})).collect();
        let mut v = json!({"kind": "polyline", "pts": pts, "closed": false, "lineWeight": HATCH});
        if let Some(c) = color {
            v["color"] = json!(c);
        }
        out.put(layer, v);
    }
    for (look, areas) in outlines.values() {
        for a in kentos_geometry_core::geom::region::union_areas(areas) {
            out.ring(
                &look.layer,
                &a.outer.pts,
                if look.heavy { HEAVY } else { LIGHT },
            );
            for h in &a.holes {
                out.ring(&look.layer, &h.pts, if look.heavy { HEAVY } else { LIGHT });
            }
        }
    }
    // What the openings show in their gaps: the frame (its two faces) or, without its depth, the glass's line.
    for g in &m.gaps {
        let gap = sec::cut_stretches(frame, std::slice::from_ref(&g.ring));
        if gap.is_empty() {
            continue;
        }
        let layer = match g.form {
            OpeningForm::Door => "MM-KAPI-GENEL",
            _ => "MM-PENC-GENEL",
        };
        let (a, b) = g.frame;
        // Where the frame's middle line crosses the section line.
        let Some(u) = crossing(frame, a, b) else {
            continue;
        };
        let offsets: Vec<f64> = match g.depth {
            Some(d) if d > 0.0 => vec![-d / 2.0, d / 2.0],
            _ => vec![0.0],
        };
        // The frame's depth runs across the wall, along the section line where the line crosses the wall square.
        for o in offsets {
            let x = u + o;
            if gap
                .iter()
                .any(|(lo, hi)| x >= *lo - 1e-9 && x <= *hi + 1e-9)
            {
                out.line(layer, P::new(x, g.sill), P::new(x, g.head), LIGHT);
            }
        }
    }
    // What is seen: on its material's layer with its depth, 1 nearest … 4 farthest (EK-4 4.14.3). A section measures
    // the depth from its plane over what it sees; an elevation from its nearest face, in slices at least a metre deep
    // (docs/adr/8043 §4): measured from the bubble 3.5 m off, the whole facade fell in the fourth slice at the faintest
    // pen, and over the facade's own depth a column 2.5 cm proud of the plaster was the first slice, the windows the
    // fourth.
    let far = s
        .seen
        .iter()
        .map(|e| e.depth)
        .fold(0.0, kentos_num::maximum);
    let (near, span) = if elevation {
        let near = s
            .seen
            .iter()
            .map(|e| e.depth)
            .fold(f64::INFINITY, kentos_num::minimum)
            .min(far);
        (near, (far - near).max(4.0))
    } else {
        (0.0, far)
    };
    let mut seen: BTreeMap<String, Vec<(P, P)>> = BTreeMap::new();
    for e in &s.seen {
        let rank = if span > 1e-6 {
            (1.0 + (4.0 * (e.depth - near) / span).floor()).clamp(1.0, 4.0) as u8
        } else {
            1
        };
        let layer = format!("{}-{rank}", m.looks[e.solid].layer);
        seen.entry(layer).or_default().push((e.a, e.b));
    }
    for (layer, pieces) in seen {
        let weight = if layer.ends_with("-1") || layer.ends_with("-2") {
            LIGHT
        } else {
            FAINT
        };
        for (a, b) in merged(pieces) {
            if !elevation || (a.y >= -1e-9 && b.y >= -1e-9) {
                out.line(&layer, a, b, weight);
                continue;
            }
            // Under the graded ground (±0.00) dashed, above it as it is.
            let at = |z: f64| {
                let t = if (b.y - a.y).abs() > 1e-12 {
                    (z - a.y) / (b.y - a.y)
                } else {
                    0.0
                };
                P::new(a.x + (b.x - a.x) * t, z)
            };
            let ((p0, p1), over) = if a.y < -1e-9 && b.y < -1e-9 {
                ((a, b), None)
            } else if a.y < -1e-9 {
                ((a, at(0.0)), Some((at(0.0), b)))
            } else {
                ((at(0.0), b), Some((a, at(0.0))))
            };
            if let Some((q0, q1)) = over {
                out.line(&layer, q0, q1, weight);
            }
            out.put(
                &layer,
                json!({"kind": "line", "a": {"x": p0.x, "y": p0.y}, "b": {"x": p1.x, "y": p1.y},
                       "lineType": "dashed", "lineWeight": weight}),
            );
        }
    }
    // The extent the annotations sit around.
    let mut lo = P::new(0.0, f64::INFINITY);
    let mut hi = P::new(frame.length, f64::NEG_INFINITY);
    for c in &s.cut {
        for q in &c.ring {
            lo.y = lo.y.min(q.y);
            hi.y = hi.y.max(q.y);
        }
    }
    for e in &s.seen {
        for q in [e.a, e.b] {
            lo.y = lo.y.min(q.y);
            hi.y = hi.y.max(q.y);
        }
    }
    if !lo.y.is_finite() {
        lo.y = 0.0;
        hi.y = 3.0;
    }
    lo.y = lo.y.min(0.0);
    // The building's ends along the line (what is cut and seen; the line's own ends lie past it): the levels, the
    // heights and the ground keep to them, not to the line's ends 1.5 m off.
    let (mut bx0, mut bx1) = (f64::INFINITY, f64::NEG_INFINITY);
    for x in s
        .cut
        .iter()
        .flat_map(|c| c.ring.iter().map(|q| q.x))
        .chain(s.seen.iter().flat_map(|e| [e.a.x, e.b.x]))
    {
        bx0 = bx0.min(x);
        bx1 = bx1.max(x);
    }
    if bx0 > bx1 {
        (bx0, bx1) = (0.0, frame.length);
    }
    // The ground (EK-4 4.30, docs/adr/8174), past the building on both sides, not across what is cut.
    ground::draw(doc, frame, &s.cut, (bx0 - 2.0, bx1 + 2.0), &mut out);
    // The storeys' levels at the left (EK-4 Şekil 4.3): the line, the triangle on it, the words over it.
    let mut marks: Vec<(f64, Option<&str>)> = m.levels.iter().map(|l| (l.2, None)).collect();
    if let Some(top) = m
        .levels
        .iter()
        .filter_map(|l| l.3.map(|h| l.2 + h))
        .fold(None, |a: Option<f64>, b| Some(a.map_or(b, |a| a.max(b))))
    {
        marks.push((top, None));
    }
    marks.push((0.0, None));
    // A roof the drawing shows (docs/adr/8044 §5; Mimarlar Odası 14.3.4 g: "Dere mahya, saçak … kotlandırılır"): the top
    // of the storey it stands on is the saçak seviyesi (PAİY 4: "son kat tavan döşemesinin üst kotu"), its ridge's top
    // the mahya.
    let shown: BTreeSet<usize> = s
        .cut
        .iter()
        .map(|c| c.solid)
        .chain(s.seen.iter().map(|e| e.solid))
        .collect();
    for r in m
        .roofs
        .iter()
        .filter(|r| r.solids.iter().any(|i| shown.contains(i)))
    {
        marks.push((r.seat, Some("Saçak")));
        if r.ridge > r.eaves + 1e-6 {
            marks.push((r.ridge, Some("Mahya")));
        }
        // Its chimneys' and vents' tops the drawing shows (14.3.4 g: "bacalar kotlandırılır").
        marks.extend(
            r.tops
                .iter()
                .filter(|(_, solid, _)| shown.contains(solid))
                .map(|(top, _, word)| (*top, Some(*word))),
        );
    }
    marks.sort_by(|a, b| a.0.total_cmp(&b.0).then(b.1.is_some().cmp(&a.1.is_some())));
    marks.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-6);
    // The heights chain at the right and the finishes' scan: the storeys', the eaves' and the ridge's levels, not a
    // chimney's or a vent's top (its level is written; a 16 cm link between a vent's top and the ridge only crowds it).
    let zs: Vec<f64> = marks
        .iter()
        .filter(|(_, word)| !matches!(word, Some("Baca" | "Hava bacası")))
        .map(|m| m.0)
        .collect();
    let x0 = bx0 - 1.0;
    let words: Vec<String> = marks
        .iter()
        .map(|(z, word)| match word {
            Some(w) => format!("{} {w}", level_words(*z)),
            None => level_words(*z),
        })
        .collect();
    // A level nearer the next one up than its words are tall (a vent's top 16 cm under the ridge) is moved left by its
    // words' width, beside it, its line drawn on to the building: printed over each other neither could be read.
    let mut shift = vec![0.0; marks.len()];
    for k in (0..marks.len().saturating_sub(1)).rev() {
        if marks[k + 1].0 - marks[k].0 < text * 2.2 {
            shift[k] = shift[k + 1] + words[k].chars().count() as f64 * text * 0.6 + text;
        }
    }
    for (k, (z, _)) in marks.iter().enumerate() {
        let x = x0 - shift[k];
        let tip = P::new(x, *z);
        let w = text * 0.6;
        out.line(
            "MM-XXXX-OLCU",
            P::new(x - 0.9, *z),
            P::new(bx0 - 0.15, *z),
            FAINT,
        );
        out.ring(
            "MM-XXXX-OLCU",
            &[
                tip,
                P::new(tip.x + w, tip.y + w * 1.2),
                P::new(tip.x - w, tip.y + w * 1.2),
            ],
            FAINT,
        );
        out.line(
            "MM-XXXX-OLCU",
            P::new(x - 0.8, *z + w * 1.2),
            P::new(x + 0.1, *z + w * 1.2),
            FAINT,
        );
        out.text(
            "MM-XXXX-OLCU",
            P::new(x - 0.75, *z + w * 1.2 + text * 0.4),
            &words[k],
            text,
            "bottomLeft",
        );
        hi.y = hi.y.max(*z);
    }
    // A roof's face cut down its fall line is given its slope over its band (Mimarlar Odası 14.3.4 g: "Çatı eğimi …
    // belirtilir"); cut across it at an angle the band's slope is not the roof's and nothing is written.
    for c in &s.cut {
        let Height::Sloped(sl) = &m.solids[c.solid].height else {
            continue;
        };
        // A downpipe's swan neck slopes too, but it is not a roof's face (docs/adr/8044 §8).
        if !m.roofs.iter().any(|r| r.solids.contains(&c.solid)) {
            continue;
        }
        let ku = sl.dx * frame.right.x + sl.dy * frame.right.y;
        let grade = kentos_num::hypot(sl.dx, sl.dy);
        if ku.abs() <= 1e-6 || (ku.abs() - grade).abs() > 1e-6 * grade.max(1.0) {
            continue;
        }
        let (u0, u1) = c
            .ring
            .iter()
            .fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| {
                (a.min(q.x), b.max(q.x))
            });
        if u1 - u0 < 1.0 {
            continue;
        }
        let mid = (u0 + u1) / 2.0;
        let top = sl.z(frame.at(mid, 0.0));
        let turn = kentos_num::atan(ku);
        let lift = text * 0.5;
        out.put(
            "MM-XXXX-ETIKET",
            json!({"kind": "text",
                   "p": {"x": mid - kentos_num::sin(turn) * lift, "y": top + kentos_num::cos(turn) * lift},
                   "text": kentos_geometry_core::geom::roof::slope_words(grade * 100.0),
                   "height": text, "rotation": turn.to_degrees(), "align": "bottomCenter", "lineWeight": FAINT}),
        );
    }
    lo.x = lo.x.min(x0 - 1.0);
    // The storeys' heights beside it on the right: a chain between the levels.
    let xd = bx1 + 1.0;
    for w in zs.windows(2) {
        let (a, b) = (w[0], w[1]);
        out.line("MM-XXXX-OLCU", P::new(xd, a), P::new(xd, b), FAINT);
        for z in [a, b] {
            out.line(
                "MM-XXXX-OLCU",
                P::new(xd - 0.08, z - 0.08),
                P::new(xd + 0.08, z + 0.08),
                FAINT,
            );
        }
        let words = format!("{:.2}", b - a).replace('.', ",");
        // Read from the right, turned a quarter (a text's turn is in degrees: given π/2 it lay almost flat, M42–M43).
        out.put(
            "MM-XXXX-OLCU",
            json!({"kind": "text", "p": {"x": xd - 0.1, "y": (a + b) / 2.0}, "text": words, "height": text,
                   "rotation": 90.0, "align": "bottomCenter", "lineWeight": FAINT}),
        );
    }
    hi.x = hi.x.max(xd + 0.5);
    // An elevation's finishes (docs/adr/8043 §10; Mimarlar Odası: "Cephe kaplama malzemesi ve renkler yazılır"): what
    // the facade shows, looked at every 25 cm over the building from ±0.00 up, the openings left out, by the finish of
    // the face seen there; each finish seen over a quarter of a square metre named once, right of the heights.
    if elevation {
        let names: BTreeMap<String, String> = doc
            .settings()
            .arch
            .as_ref()
            .map(|a| {
                a.materials
                    .iter()
                    .map(|mat| (mat.id.clone(), mat.name.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let gaps: Vec<(f64, f64, f64, f64)> = m
            .gaps
            .iter()
            .filter(|g| !g.ring.is_empty())
            .map(|g| {
                let us = g.ring.iter().map(|q| frame.u(*q));
                (
                    us.clone().fold(f64::INFINITY, f64::min),
                    us.fold(f64::NEG_INFINITY, f64::max),
                    g.sill,
                    g.head,
                )
            })
            .collect();
        let top = zs.last().copied().unwrap_or(hi.y);
        let step = 0.25;
        let mut seen_finish: BTreeMap<String, Vec<P>> = BTreeMap::new();
        let mut u = bx0 + step / 2.0;
        while u < bx1 {
            let mut z = step / 2.0;
            while z < top {
                let opening = gaps
                    .iter()
                    .any(|(u0, u1, s0, s1)| u > *u0 && u < *u1 && z > *s0 && z < *s1);
                if !opening
                    && let Some((k, _)) = sec::seen_at(frame, &m.solids, P::new(u, z))
                    && let Some(f) = m.solids[k].finish.as_deref()
                {
                    let name = names.get(f).cloned().unwrap_or_else(|| f.to_owned());
                    seen_finish.entry(name).or_default().push(P::new(u, z));
                }
                z += step;
            }
            u += step;
        }
        // The highest finish first; each leader from its seen point nearest its words, so it stays short and runs
        // across nothing but the facade's edge (from the middle, the first leader crossed a window).
        let mut finishes: Vec<(String, Vec<P>)> = seen_finish
            .into_iter()
            .filter(|(_, at)| at.len() >= 4)
            .collect();
        let highest = |at: &[P]| at.iter().map(|q| q.y).fold(f64::NEG_INFINITY, f64::max);
        finishes.sort_by(|a, b| highest(&b.1).total_cmp(&highest(&a.1)).then(a.0.cmp(&b.0)));
        let lx = xd + 1.2;
        for (k, (name, at)) in finishes.iter().enumerate() {
            let ly = top - 0.4 - k as f64 * 3.0 * text;
            let elbow = P::new(lx - 0.2, ly);
            let Some(from) = at.iter().copied().min_by(|a, b| {
                let da = kentos_num::powi(a.x - elbow.x, 2) + kentos_num::powi(a.y - elbow.y, 2);
                let db = kentos_num::powi(b.x - elbow.x, 2) + kentos_num::powi(b.y - elbow.y, 2);
                da.total_cmp(&db)
            }) else {
                continue;
            };
            out.line("MM-XXXX-ETIKET", from, elbow, FAINT);
            out.line("MM-XXXX-ETIKET", elbow, P::new(lx - 0.05, ly), FAINT);
            out.put(
                "MM-XXXX-ETIKET",
                json!({"kind": "circle", "c": {"x": from.x, "y": from.y}, "r": 0.3 * text, "lineWeight": FAINT}),
            );
            out.text("MM-XXXX-ETIKET", P::new(lx, ly), name, text, "middleLeft");
            hi.x = hi.x.max(lx + 0.6 * text * name.chars().count() as f64);
        }
    }
    // The grids the line crosses (EK-4 Şekil 4.5): a dash-dot line up the section and its bubble under it, the
    // bubbles in one row (the lines' ends fixed before the first: lowering them per grid stepped the bubbles down).
    let mut grid_seen: BTreeSet<String> = BTreeSet::new();
    let (z0, z1) = (lo.y - 0.6, hi.y + 0.4);
    let mut under = lo.y;
    for e in doc.entities() {
        let Entity::Grid(g) = e else { continue };
        if g.grid.pts.len() != 2
            || g.grid
                .bulges
                .as_ref()
                .is_some_and(|b| b.iter().any(|x| *x != 0.0))
        {
            continue;
        }
        let Some(u) = crossing(frame, p(g.grid.pts[0]), p(g.grid.pts[1])) else {
            continue;
        };
        if !(0.0..=frame.length).contains(&u) || !grid_seen.insert(g.grid.label.clone()) {
            continue;
        }
        let r = g.grid.bubble_size.unwrap_or(8.0) / 1000.0 * plot / 2.0;
        out.put(
            "MM-AKSS-GENEL",
            json!({"kind": "line", "a": {"x": u, "y": z0}, "b": {"x": u, "y": z1}, "lineType": "dashdot",
                   "lineWeight": FAINT}),
        );
        out.put(
            "MM-AKSS-GENEL",
            json!({"kind": "circle", "c": {"x": u, "y": z0 - r}, "r": r, "lineWeight": FAINT}),
        );
        out.text(
            "MM-AKSS-GENEL",
            P::new(u, z0 - r),
            &g.grid.label,
            text,
            "middleCenter",
        );
        under = under.min(z0 - 2.0 * r);
    }
    lo.y = under;
    // The rooms the line passes through: their numbers and names in the room's stretch where they touch no line (TS EN
    // ISO 3098-0: no line runs through words; a grid's line often runs through a room's middle, a stair through a
    // stair hall's): mid height in the middle first, then aside, higher or lower; with no such place in the middle,
    // masked (the text's “fon”).
    let mut busy = Busy::of(&out, &s.cut, text);
    for e in doc.entities().filter(|_| !elevation) {
        let Entity::Space(sp) = e else { continue };
        let rings: Vec<Vec<P>> = sp
            .space
            .parts
            .iter()
            .flat_map(|part| std::iter::once(&part.outer).chain(&part.holes))
            .map(|r| r.pts.iter().map(|q| p(*q)).collect())
            .collect();
        let Some((a, b)) = sec::cut_stretches(frame, &rings)
            .into_iter()
            .max_by(|x, y| (x.1 - x.0).total_cmp(&(y.1 - y.0)))
        else {
            continue;
        };
        let words = crate::elevations::label_of(sp);
        let wide = words.chars().count() as f64 * text * 0.6;
        if b - a < wide + 0.1 {
            continue;
        }
        let floor = doc.room_floor(&sp.space).0;
        let top = doc
            .room_height(&sp.space)
            .map_or(floor + 2.5, |h| h.ceiling);
        let (at, mask) = busy.room_spot((a, b), (floor, top), wide);
        busy.take(at, wide);
        let mut v = json!({"kind": "text", "p": {"x": at.x, "y": at.y}, "text": words, "height": text,
                           "rotation": 0.0, "align": "middleCenter", "lineWeight": FAINT});
        if mask {
            v["mask"] = json!(true);
        }
        out.put("MM-XXXX-ETIKET", v);
    }
    // The title and the scale under it.
    let tx = (bx0 + bx1) / 2.0;
    out.text(
        "MM-XXXX-ETIKET",
        P::new(tx, lo.y - 0.9),
        &match view {
            View::Section(words) => title(words),
            View::Elevation(f) => format!("{} GÖRÜNÜŞÜ", f.upper),
        },
        title_height,
        "bottomCenter",
    );
    out.text(
        "MM-XXXX-ETIKET",
        P::new(tx, lo.y - 1.2),
        &format!("Ölçek 1/{plot:.0}"),
        text,
        "topCenter",
    );
    lo.y -= 1.6;
    let entities = out
        .entities
        .into_iter()
        .filter_map(|v| serde_json::from_value(v).ok())
        .collect();
    Drawn {
        entities,
        layers: out.layers,
        left: m.left.iter().cloned().collect(),
        lo,
        hi,
    }
}

/// What a room's words must not touch: the lines and outlines drawn so far, what is cut, the words placed.
pub(super) struct Busy {
    pub(super) lines: Vec<(P, P)>,
    pub(super) areas: Vec<Vec<P>>,
    /// The words' height.
    pub(super) text: f64,
}
