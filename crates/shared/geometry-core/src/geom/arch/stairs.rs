//! Stairs, winders and ramps: their bands, treads, measures and checks (arch.rs re-exports it).

use super::*;

/// A stair's landings (docs/adr/0704 §2): the walking line's at its turns, two that leave less than a tread between
/// them made one, so that no riser falls between them (a U-stair's flights a width apart share one landing).
pub fn stair_landings(walk: &Walk, spec: &StairSpec) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    // A balanced stair's turns are its winders' (docs/adr/8045 §1).
    if balanced(walk, spec) {
        return out;
    }
    for (a, b) in walk.landings(spec.landing()) {
        match out.last_mut() {
            Some(last) if a - last.1 < spec.tread - EPS => last.1 = kentos_num::maximum(last.1, b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// Where a stair's walking line ends to hold its risers exactly (docs/adr/0704 §1, `fit`): its last point moved along
/// its last segment so that the line ends at its last riser. None when the risers end before that segment begins (or
/// at its start), or the fields hold no riser or tread.
pub fn stair_fit_end(pts: &[Vec2], spec: &StairSpec) -> Option<Vec2> {
    let n = pts.len();
    if n < 2 || !(spec.risers >= 1.0 && spec.tread > 0.0) || spec.bulge != 0.0 {
        return None;
    }
    let (prev, last) = (pts[n - 2], pts[n - 1]);
    let d = unit(Vec2::new(last.x - prev.x, last.y - prev.y));
    if d.x == 0.0 && d.y == 0.0 {
        return None;
    }
    let start = Walk::of(&pts[..n - 1]).length();
    // Far enough for every riser past every landing: the line's end cuts no landing short.
    let reach = (spec.risers + 1.0) * spec.tread + n as f64 * spec.landing();
    let mut far = pts.to_vec();
    far[n - 1] = Vec2::new(prev.x + d.x * reach, prev.y + d.y * reach);
    let (stations, missing) = riser_stations(&Walk::of(&far), spec);
    let end = *stations.last()?;
    if missing > 0 || end - start <= EPS {
        return None;
    }
    let t = end - start;
    Some(Vec2::new(prev.x + d.x * t, prev.y + d.y * t))
}

/// Where a curved stair's walking line ends to hold its risers exactly (docs/adr/0709): round its arc's centre from its
/// start, its turn as long as its risers need (its last riser `risers − 1` treads on); the new end and bulge. None
/// without an arc, a riser or a tread, or when the risers need a whole turn or more.
pub fn stair_fit_arc(pts: &[Vec2], spec: &StairSpec) -> Option<(Vec2, f64)> {
    if pts.len() != 2 || !(spec.risers >= 1.0 && spec.tread > 0.0) {
        return None;
    }
    let a = crate::geom::bulge::bulge_arc(pts[0], pts[1], spec.bulge)?;
    let length = (spec.risers - 1.0) * spec.tread;
    let turn = if a.sweep < 0.0 { -1.0 } else { 1.0 };
    let sweep = turn * length / a.r;
    if !(sweep.abs() > EPS && sweep.abs() < 2.0 * kentos_num::PI - EPS) {
        return None;
    }
    let t = a.a0 + sweep;
    Some((
        Vec2::new(a.c.x + a.r * cos(t), a.c.y + a.r * sin(t)),
        crate::geom::bulge::bulge_of_sweep(sweep),
    ))
}

/// A stair's band (docs/adr/0709): a straight stair's mitred polygon, a curved one's ring of its two arcs.
pub fn stair_band(pts: &[Vec2], spec: &StairSpec) -> Shape {
    let walk = Walk::curved(pts, spec.bulge);
    if walk.arc.is_none() {
        return polygon(band(pts, spec.width / 2.0));
    }
    let half = spec.width / 2.0;
    let side = |s: f64, k: f64| {
        let (p, d) = walk.point(s);
        let n = d.perp();
        Vec2::new(p.x + n.x * half * k, p.y + n.y * half * k)
    };
    let l = walk.length();
    bulged_polygon(
        vec![side(0.0, 1.0), side(l, 1.0), side(l, -1.0), side(0.0, -1.0)],
        vec![spec.bulge, 0.0, -spec.bulge, 0.0],
    )
}

/// A curved stair's railings (docs/adr/0709): each side's arc `RAILING_INSET` inside its band, split at the cut as a
/// straight stair's are; each with whether it lies past the cut.
pub(super) fn arc_railings(
    walk: &Walk,
    spec: &StairSpec,
    cut: Option<(f64, f64)>,
) -> Vec<(Shape, bool)> {
    let mut out = Vec::new();
    let (Some(r), Some(a)) = (spec.railings, walk.arc) else {
        return out;
    };
    let turn = if a.sweep < 0.0 { -1.0 } else { 1.0 };
    let off = kentos_num::maximum(spec.width / 2.0 - RAILING_INSET, 0.0);
    let total = walk.length();
    for (on_left, on) in [(true, r.left()), (false, r.right())] {
        if !on {
            continue;
        }
        let k = if on_left { 1.0 } else { -1.0 };
        let at = |s: f64| {
            let (p, d) = walk.point(s);
            let n = d.perp();
            Vec2::new(p.x + n.x * off * k, p.y + n.y * off * k)
        };
        let arc = |s0: f64, s1: f64| {
            arc_polyline(
                at(s0),
                at(s1),
                crate::geom::bulge::bulge_of_sweep(turn * (s1 - s0) / a.r),
            )
        };
        match cut.map(|(l, r)| if on_left { l } else { r }) {
            Some(c) if c > EPS && c < total - EPS => {
                out.push((arc(0.0, c), false));
                out.push((arc(c, total), true));
            }
            Some(c) if c <= EPS => out.push((arc(0.0, total), true)),
            _ => out.push((arc(0.0, total), false)),
        }
    }
    out
}

/// A railing's line on one side of a walking line (docs/adr/0705 §2): its band's side `RAILING_INSET` inside, mitred at
/// the turns, from the start to the end; `left`: the walking line's left.
pub fn railing_line(pts: &[Vec2], half: f64, left: bool) -> Vec<Vec2> {
    let n = pts.len();
    let b = band(pts, kentos_num::maximum(half - RAILING_INSET, 0.0));
    if b.len() != 2 * n {
        return Vec::new();
    }
    if left {
        b[..n].to_vec()
    } else {
        b[n..].iter().rev().copied().collect()
    }
}

/// A railing's line cut where its walking line is `s` along: the part before and the part after; a turn at `s` keeps
/// its mitred corner.
pub(super) fn railing_split(
    walk: &Walk,
    line: &[Vec2],
    half: f64,
    left: bool,
    s: f64,
) -> (Vec<Vec2>, Vec<Vec2>) {
    if let Some(k) = walk.at.iter().position(|a| (a - s).abs() <= EPS) {
        return (line[..=k].to_vec(), line[k..].to_vec());
    }
    let off = kentos_num::maximum(half - RAILING_INSET, 0.0) * if left { 1.0 } else { -1.0 };
    let (p, d) = walk.point(s);
    let n = d.perp();
    let at = Vec2::new(p.x + n.x * off, p.y + n.y * off);
    let mut before: Vec<Vec2> = Vec::new();
    let mut after = vec![at];
    for (k, v) in line.iter().enumerate() {
        if walk.at[k] < s {
            before.push(*v);
        } else {
            after.push(*v);
        }
    }
    before.push(at);
    (before, after)
}

/// A stair's or ramp's railing lines in order (left, then right; each before, then past `cut`), each with whether it
/// lies past the cut: `cut` an arc length on the left and one a tread further on the right, as the cut line runs.
pub(super) fn railing_lines(
    walk: &Walk,
    sides: Option<Railings>,
    half: f64,
    cut: Option<(f64, f64)>,
) -> Vec<(Vec<Vec2>, bool)> {
    let mut out = Vec::new();
    let Some(r) = sides else { return out };
    for (left, on) in [(true, r.left()), (false, r.right())] {
        if !on {
            continue;
        }
        let line = railing_line(&walk.pts, half, left);
        if line.len() < 2 {
            continue;
        }
        let Some((on_left, on_right)) = cut else {
            out.push((line, false));
            continue;
        };
        let at = if left { on_left } else { on_right };
        let (before, after) = railing_split(walk, &line, half, left, at);
        if before.len() >= 2 {
            out.push((before, false));
        }
        if after.len() >= 2 {
            out.push((after, true));
        }
    }
    out
}

/// The riser a stair's cut line stands at, 1 up to its risers drawn; none without a cut.
pub(super) fn cut_riser(spec: &StairSpec, stations: &[f64]) -> Option<usize> {
    spec.cut
        .map(|c| (if c > 1.0 { c as usize } else { 1 }).min(stations.len()))
}

/// Where a stair's cut line crosses its left and its right side: its riser's arc length and a tread further on.
pub(super) fn cut_span(walk: &Walk, spec: &StairSpec, stations: &[f64]) -> Option<(f64, f64)> {
    match cut_riser(spec, stations) {
        Some(c) if c > 0 => {
            let s = stations[c - 1];
            Some((s, kentos_num::minimum(s + spec.tread, walk.length())))
        }
        _ => None,
    }
}

/// A stair's railings (docs/adr/0705 §2): each side's line, the part over its cut (dashed in its pieces) apart; none
/// for a curved stair (its are arcs: [`stair_railing_arcs`]).
pub fn stair_railings(pts: &[Vec2], spec: &StairSpec) -> Vec<(Vec<Vec2>, bool)> {
    if pts.len() < 2 || spec.bulge != 0.0 {
        return Vec::new();
    }
    let walk = Walk::of(pts);
    let (stations, _) = riser_stations(&walk, spec);
    let at = cut_span(&walk, spec, &stations);
    railing_lines(&walk, spec.railings, spec.width / 2.0, at)
}

/// A curved stair's railings (docs/adr/0709): each side's arc, the part over its cut apart; none for a straight one.
pub fn stair_railing_arcs(pts: &[Vec2], spec: &StairSpec) -> Vec<(Shape, bool)> {
    let walk = Walk::curved(pts, spec.bulge);
    if walk.arc.is_none() {
        return Vec::new();
    }
    let (stations, _) = riser_stations(&walk, spec);
    let at = cut_span(&walk, spec, &stations);
    arc_railings(&walk, spec, at)
}

/// A ramp's railings (docs/adr/0705 §2): each side's whole line (never past a cut).
pub fn ramp_railings(pts: &[Vec2], spec: &RampSpec) -> Vec<(Vec<Vec2>, bool)> {
    if pts.len() < 2 {
        return Vec::new();
    }
    railing_lines(&Walk::of(pts), spec.railings, spec.width / 2.0, None)
}

pub(super) fn railing_pieces(out: &mut Vec<Piece>, lines: Vec<(Vec<Vec2>, bool)>) {
    for (line, over) in lines {
        let mut p = piece(polyline(line));
        if over {
            p.stroke.line_type = Some("dashed".into());
        }
        out.push(p);
    }
}

/// The walking line's band, `half` each side, mitred at the turns: its left side from the start, then its right side
/// back.
pub fn band(pts: &[Vec2], half: f64) -> Vec<Vec2> {
    let n = pts.len();
    if n < 2 {
        return Vec::new();
    }
    let dirs: Vec<Vec2> = pts
        .windows(2)
        .map(|w| unit(Vec2::new(w[1].x - w[0].x, w[1].y - w[0].y)))
        .collect();
    let side = |sign: f64| -> Vec<Vec2> {
        (0..n)
            .map(|i| {
                let p = pts[i];
                let (a, b) = (
                    dirs[i.saturating_sub(1).min(n - 2)].perp(),
                    dirs[i.min(n - 2)].perp(),
                );
                let m = if i == 0 || i == n - 1 {
                    if i == 0 { b } else { a }
                } else {
                    let dot = a.x * b.x + a.y * b.y;
                    if 1.0 + dot < 1e-12 {
                        b
                    } else {
                        Vec2::new((a.x + b.x) / (1.0 + dot), (a.y + b.y) / (1.0 + dot))
                    }
                };
                Vec2::new(p.x + m.x * half * sign, p.y + m.y * half * sign)
            })
            .collect()
    };
    let mut out = side(1.0);
    let mut right = side(-1.0);
    right.reverse();
    out.extend(right);
    out
}

/// A line across the band at arc length `s`.
pub(super) fn across(walk: &Walk, s: f64, half: f64) -> Shape {
    let (p, d) = walk.point(s);
    let n = d.perp();
    line(
        Vec2::new(p.x + n.x * half, p.y + n.y * half),
        Vec2::new(p.x - n.x * half, p.y - n.y * half),
    )
}

/// A balanced stair's turn (balansman, docs/adr/8045 §1; PAİY 31/2-c "Balansmanlı (dengelenmiş) merdivenlerde"): the
/// walking line's arc length at its corner, how far either side along the walking line its treads are balanced (its
/// winders × its tread), how much shorter its inner side runs (twice its half width × the tangent of half its turn)
/// and whether that side is the walking line's left; the walking line's point it turns at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WinderTurn {
    pub corner: f64,
    pub reach: f64,
    pub shortening: f64,
    pub left: bool,
    pub k: usize,
}

/// Whether a stair's turns are balanced: a straight walking line that turns, with winders and a tread.
pub(super) fn balanced(walk: &Walk, spec: &StairSpec) -> bool {
    walk.arc.is_none()
        && walk.pts.len() >= 3
        && spec.tread > EPS
        && spec.winders.is_some_and(|w| w >= 1.0)
}

/// A balanced stair's turns in order (docs/adr/8045 §1); none for a stair with landings.
pub fn winder_turns(walk: &Walk, spec: &StairSpec) -> Vec<WinderTurn> {
    if !balanced(walk, spec) {
        return Vec::new();
    }
    let half = spec.width / 2.0;
    let reach = spec.winders.unwrap_or(0.0).floor() * spec.tread;
    let n = walk.pts.len();
    (1..n - 1)
        .filter_map(|k| {
            let (a, b, c) = (walk.pts[k - 1], walk.pts[k], walk.pts[k + 1]);
            let d1 = unit(Vec2::new(b.x - a.x, b.y - a.y));
            let d2 = unit(Vec2::new(c.x - b.x, c.y - b.y));
            let cross = d1.x * d2.y - d1.y * d2.x;
            let dot = d1.x * d2.x + d1.y * d2.y;
            // tan(θ/2) = sin θ / (1 + cos θ) for the unit directions.
            (cross.abs() > 1e-9 && 1.0 + dot > 1e-9).then(|| WinderTurn {
                corner: walk.at[k],
                reach,
                shortening: 2.0 * half * cross.abs() / (1.0 + dot),
                left: cross > 0.0,
                k,
            })
        })
        .collect()
}

/// How much of a balanced turn's inner side lies behind the walking line at its arc length `s`, from its zone's start
/// on: the length the inner side loses, taken linearly more towards the corner (a tread there the narrowest, those at
/// the zone's ends square to the walking line), all of it past the zone.
pub(super) fn winder_lost(t: &WinderTurn, s: f64) -> f64 {
    let (c, d, sh) = (t.corner, t.reach, t.shortening);
    if s <= c - d {
        return 0.0;
    }
    if s >= c + d {
        return sh;
    }
    if s <= c {
        let x = s - (c - d);
        sh * x * x / (2.0 * d * d)
    } else {
        let y = s - c;
        sh / 2.0 + sh * (y - y * y / (2.0 * d)) / d
    }
}

/// One side of a band, from its start: its left, else its right.
pub(super) fn band_side(pts: &[Vec2], half: f64, on_left: bool) -> Vec<Vec2> {
    let n = pts.len();
    let b = band(pts, half);
    if b.len() != 2 * n {
        return Vec::new();
    }
    if on_left {
        b[..n].to_vec()
    } else {
        b[n..].iter().rev().copied().collect()
    }
}

/// The arc length along `line` of its point `p` on its segment `j`.
pub(super) fn arc_on(line: &[Vec2], j: usize, p: Vec2) -> f64 {
    let before: f64 = line[..=j]
        .windows(2)
        .map(|w| hypot(w[1].x - w[0].x, w[1].y - w[0].y))
        .sum();
    before + hypot(p.x - line[j].x, p.y - line[j].y)
}

/// The point at arc length `u` along `line` (its ends past them).
pub(super) fn point_on(line: &[Vec2], u: f64) -> Vec2 {
    let mut left_over = u;
    for w in line.windows(2) {
        let l = hypot(w[1].x - w[0].x, w[1].y - w[0].y);
        if left_over <= l || l <= EPS {
            let t = if l <= EPS { 0.0 } else { left_over / l };
            return Vec2::new(
                w[0].x + (w[1].x - w[0].x) * t,
                w[0].y + (w[1].y - w[0].y) * t,
            );
        }
        left_over -= l;
    }
    line.last().copied().unwrap_or(Vec2::new(0.0, 0.0))
}

/// The balanced turn whose zone holds walking line arc length `s` (its ends excluded).
pub(super) fn winder_turn_at(turns: &[WinderTurn], s: f64) -> Option<&WinderTurn> {
    turns
        .iter()
        .find(|t| s > t.corner - t.reach + EPS && s < t.corner + t.reach - EPS)
}

/// Where a balanced turn's riser at walking line arc length `s` meets its inner side: that side's arc length from its
/// start and the point.
pub(super) fn winder_inner(
    walk: &Walk,
    spec: &StairSpec,
    t: &WinderTurn,
    s: f64,
) -> Option<(f64, Vec2)> {
    let half = spec.width / 2.0;
    let side = band_side(&walk.pts, half, t.left);
    if side.len() < 2 || t.k == 0 {
        return None;
    }
    let s0 = t.corner - t.reach;
    let (p0, d0) = walk.point(s0);
    let k = if t.left { 1.0 } else { -1.0 };
    let n0 = d0.perp();
    let foot = Vec2::new(p0.x + n0.x * half * k, p0.y + n0.y * half * k);
    let u = arc_on(&side, t.k - 1, foot) + (s - s0) - winder_lost(t, s);
    Some((u, point_on(&side, u)))
}

/// A riser's line across the band at walking line arc length `s`, its left end first (docs/adr/8045 §1): square to
/// the walking line; in a balanced turn's zone from where it meets the inner side, through the walking line, to the
/// outer side.
pub fn riser_ends(walk: &Walk, spec: &StairSpec, s: f64) -> (Vec2, Vec2) {
    let half = spec.width / 2.0;
    let (p, d) = walk.point(s);
    let n = d.perp();
    let square = (
        Vec2::new(p.x + n.x * half, p.y + n.y * half),
        Vec2::new(p.x - n.x * half, p.y - n.y * half),
    );
    let turns = winder_turns(walk, spec);
    let Some(t) = winder_turn_at(&turns, s) else {
        return square;
    };
    let Some((_, q)) = winder_inner(walk, spec, t, s) else {
        return square;
    };
    let v = Vec2::new(p.x - q.x, p.y - q.y);
    let l = hypot(v.x, v.y);
    if l <= EPS {
        return square;
    }
    let v = Vec2::new(v.x / l, v.y / l);
    // The outer side, the ray from the walking line on.
    let outer = band_side(&walk.pts, half, !t.left);
    let mut far: Option<f64> = None;
    for w in outer.windows(2) {
        let e = Vec2::new(w[1].x - w[0].x, w[1].y - w[0].y);
        let den = v.x * e.y - v.y * e.x;
        if den.abs() <= EPS {
            continue;
        }
        let r = Vec2::new(w[0].x - p.x, w[0].y - p.y);
        let a = (r.x * e.y - r.y * e.x) / den;
        let b = (r.x * v.y - r.y * v.x) / den;
        if a > EPS && (-EPS..=1.0 + EPS).contains(&b) && far.is_none_or(|f| a < f) {
            far = Some(a);
        }
    }
    let Some(a) = far else {
        return square;
    };
    let o = Vec2::new(p.x + v.x * a, p.y + v.y * a);
    if t.left { (q, o) } else { (o, q) }
}

/// Where a point `p` lying on `line` (within 1 mm) is along it, from its start.
pub(super) fn arc_along(line: &[Vec2], p: Vec2) -> f64 {
    let mut best = (f64::INFINITY, 0.0);
    let mut at = 0.0;
    for w in line.windows(2) {
        let (a, b) = (w[0], w[1]);
        let l = hypot(b.x - a.x, b.y - a.y);
        if l > EPS {
            let t = maximum(
                0.0,
                minimum(
                    l,
                    ((p.x - a.x) * (b.x - a.x) + (p.y - a.y) * (b.y - a.y)) / l,
                ),
            );
            let q = Vec2::new(a.x + (b.x - a.x) * t / l, a.y + (b.y - a.y) * t / l);
            let d = hypot(p.x - q.x, p.y - q.y);
            if d < best.0 {
                best = (d, at + t);
            }
        }
        at += l;
    }
    best.1
}

/// A tread's outline between its risers at walking line arc lengths `a` and `b` (docs/adr/8045 §2), counter-clockwise:
/// the two risers' ends ([`riser_ends`]) and the band's corners between them on each side; a balanced turn's winder
/// holds the inner corner or the outer one it wraps.
pub fn tread_ring(walk: &Walk, spec: &StairSpec, a: f64, b: f64) -> Vec<Vec2> {
    let half = spec.width / 2.0;
    let (la, ra) = riser_ends(walk, spec, a);
    let (lb, rb) = riser_ends(walk, spec, b);
    let between = |line: &[Vec2], from: Vec2, to: Vec2| -> Vec<Vec2> {
        let (u0, u1) = (arc_along(line, from), arc_along(line, to));
        let mut at = 0.0;
        let mut out = Vec::new();
        for (k, w) in line.windows(2).enumerate() {
            at += hypot(w[1].x - w[0].x, w[1].y - w[0].y);
            if k + 2 < line.len() && at > u0 + 1e-9 && at < u1 - 1e-9 {
                out.push(w[1]);
            }
        }
        out
    };
    let left_side = band_side(&walk.pts, half, true);
    let right_side = band_side(&walk.pts, half, false);
    let mut ring = vec![ra];
    ring.extend(between(&right_side, ra, rb));
    ring.push(rb);
    ring.push(lb);
    let mut back = between(&left_side, la, lb);
    back.reverse();
    ring.extend(back);
    ring.push(la);
    let twice: f64 = 2.0 * crate::geometry::ring_area(&ring);
    if twice < 0.0 {
        ring.reverse();
    }
    ring
}

/// [`riser_ends`] as a line.
pub(super) fn riser_line(walk: &Walk, spec: &StairSpec, s: f64) -> Shape {
    let (a, b) = riser_ends(walk, spec, s);
    line(a, b)
}

/// A balanced stair's treads in its turns' zones (docs/adr/8045 §1; PAİY 31/2-c: "basamak genişliği en dar kenarda
/// 0.10 metre, basamak ortasında 0.27 metreden az olamaz"): each tread's number (from 0, after its riser) with its
/// width at the inner side, between its two risers along it, and in its middle, on the walking line.
pub fn winder_treads(pts: &[Vec2], spec: &StairSpec) -> Vec<(usize, f64, f64)> {
    let walk = Walk::of(pts);
    let turns = winder_turns(&walk, spec);
    if turns.is_empty() {
        return Vec::new();
    }
    let (stations, _) = riser_stations(&walk, spec);
    let mut out = Vec::new();
    for (i, w) in stations.windows(2).enumerate() {
        let mid = (w[0] + w[1]) / 2.0;
        let Some(t) = winder_turn_at(&turns, mid) else {
            continue;
        };
        if let (Some((ua, _)), Some((ub, _))) = (
            winder_inner(&walk, spec, t, w[0]),
            winder_inner(&walk, spec, t, w[1]),
        ) {
            out.push((i, (ub - ua).abs(), w[1] - w[0]));
        }
    }
    out
}

/// Why a balanced stair cannot be drawn (docs/adr/8045 §1), in the words a refusal says; none when it can or has
/// landings. Its zones lie in their two flights and apart; a zone shorter than its inner side's loss would turn its
/// inner risers back.
pub fn winder_problem(pts: &[Vec2], spec: &StairSpec) -> Option<String> {
    let w = spec.winders?;
    if spec.bulge != 0.0 {
        return Some(
            "Döner merdivende balansman olmaz: basamakları zaten yay boyunca dengeli.".into(),
        );
    }
    if pts.len() < 3 {
        return Some("Balansman merdivenin dönüşünde olur; düz merdivenin dönüşü yok.".into());
    }
    if w < 1.0 || w.fract() != 0.0 {
        return Some(
            "Balansman basamağı dönüşün iki yanında 1 ya da daha çok tam basamaktır.".into(),
        );
    }
    let walk = Walk::of(pts);
    let turns = winder_turns(&walk, spec);
    for (j, t) in turns.iter().enumerate() {
        if t.reach <= t.shortening + EPS {
            let least = (t.shortening / spec.tread).floor() + 1.0;
            return Some(format!(
                "Balansman için dönüşün iki yanında en az {} basamak gerekir; iç kenar dönüşte {} m kısalıyor.",
                fixed(least, 0),
                fixed(t.shortening, 2)
            ));
        }
        let (from, to) = (walk.at[t.k - 1], walk.at[t.k + 1]);
        if t.corner - t.reach < from - EPS || t.corner + t.reach > to + EPS {
            return Some(format!(
                "Balansman kola sığmıyor: dönüşün iki yanında {} m dengelenecek, kollar {} m ve {} m. Balansman \
                 basamağını azaltın ya da kolu uzatın.",
                fixed(t.reach, 2),
                fixed(t.corner - from, 2),
                fixed(to - t.corner, 2)
            ));
        }
        if let Some(next) = turns.get(j + 1)
            && next.corner - next.reach < t.corner + t.reach - EPS
        {
            return Some(format!(
                "İki dönüşün balansmanı çakışıyor: aradaki kol {} m, ikisine {} m gerekir. Balansman basamağını azaltın \
                 ya da dönüşlerde sahanlık kullanın.",
                fixed(next.corner - t.corner, 2),
                fixed(t.reach + next.reach, 2)
            ));
        }
    }
    None
}

/// The fewest winders either side of each turn that draw the stair with no tread narrower than `narrow` at its inner
/// side (PAİY 31/2-c: 0.10 m), up to 40; none when no count does.
pub fn winders_for(pts: &[Vec2], spec: &StairSpec, narrow: f64) -> Option<f64> {
    (1..=40).map(f64::from).find(|&n| {
        let s = StairSpec {
            winders: Some(n),
            ..spec.clone()
        };
        winder_problem(pts, &s).is_none()
            && winder_treads(pts, &s)
                .iter()
                .all(|(_, inner, _)| *inner >= narrow - 1e-9)
    })
}

/// The arc lengths of a stair's risers in order, as many as its walking line holds (docs/adr/0343 §2): from its start
/// a tread apart; a riser that falls inside a landing moves to the landing's end. Then the risers that do not fit.
pub fn riser_stations(walk: &Walk, spec: &StairSpec) -> (Vec<f64>, u32) {
    let landings = stair_landings(walk, spec);
    let total = walk.length();
    let mut out = Vec::new();
    let mut s = 0.0;
    let risers = if spec.risers > 0.0 {
        spec.risers as u32
    } else {
        0
    };
    let mut missing = 0;
    for _ in 0..risers {
        if let Some((_, b)) = landings.iter().find(|(a, b)| s > *a + EPS && s < *b - EPS) {
            s = *b;
        }
        if s > total + EPS {
            missing += 1;
        } else {
            out.push(s);
        }
        s += spec.tread;
    }
    (out, missing)
}

pub(super) fn arrow(walk: &Walk, from: f64, to: f64, scale: f64) -> Vec<Shape> {
    if let Some(a) = &walk.arc {
        // A curved stair's arrow runs round its walking line (docs/adr/0709).
        let turn = if a.sweep < 0.0 { -1.0 } else { 1.0 };
        let (tip, d) = walk.point(to);
        let head = HEAD_MM * scale / 1000.0;
        let back = Vec2::new(-d.x, -d.y);
        let wing = |w: f64| {
            let w = turned(back, w);
            line(tip, Vec2::new(tip.x + w.x * head, tip.y + w.y * head))
        };
        return vec![
            arc_polyline(
                walk.point(from).0,
                tip,
                crate::geom::bulge::bulge_of_sweep(turn * (to - from) / a.r),
            ),
            wing(kentos_num::PI / 6.0),
            wing(-kentos_num::PI / 6.0),
            Shape::Circle {
                c: walk.point(from).0,
                r: DOT_MM * scale / 1000.0,
                z: None,
            },
        ];
    }
    let mut pts = vec![walk.point(from).0];
    for (k, &s) in walk.at.iter().enumerate() {
        if s > from + EPS && s < to - EPS {
            pts.push(walk.pts[k]);
        }
    }
    let (tip, d) = walk.point(to);
    pts.push(tip);
    let head = HEAD_MM * scale / 1000.0;
    let back = Vec2::new(-d.x, -d.y);
    let wing = |a: f64| {
        let w = turned(back, a);
        line(tip, Vec2::new(tip.x + w.x * head, tip.y + w.y * head))
    };
    let r = DOT_MM * scale / 1000.0;
    vec![
        polyline(pts),
        wing(kentos_num::PI / 6.0),
        wing(-kentos_num::PI / 6.0),
        Shape::Circle {
            c: walk.point(from).0,
            r,
            z: None,
        },
    ]
}

/// A curved stair's centre post (docs/adr/0724 §3): a circle of its diameter at its arc's centre.
pub(super) fn post_piece(walk: &Walk, spec: &StairSpec, out: &mut Vec<Piece>) {
    if let (Some(d), Some(a)) = (spec.post, walk.arc)
        && d > 0.0
    {
        out.push(piece(Shape::Circle {
            c: a.c,
            r: d / 2.0,
            z: None,
        }));
    }
}

/// What a stair shows on the plan of the level above its own (docs/adr/0724 §4): its part past its cut line, the cut
/// line, its risers, landings' edges and railings past the cut, its end, the arrow from the cut up and its centre
/// post; nothing for one without a cut (it does not reach the plan's cut plane).
pub fn stair_upper_pieces(pts: &[Vec2], spec: &StairSpec, scale: f64) -> Vec<Piece> {
    stair_upper_pieces_at(pts, spec, scale, Level::Whole)
}

/// [`stair_upper_pieces`] at `level`: beyond 1:150 without its railings (docs/adr/8011).
pub(super) fn stair_upper_pieces_at(
    pts: &[Vec2],
    spec: &StairSpec,
    scale: f64,
    level: Level,
) -> Vec<Piece> {
    let mut out = Vec::new();
    if pts.len() < 2 {
        return out;
    }
    let walk = Walk::curved(pts, spec.bulge);
    let half = spec.width / 2.0;
    let (stations, _) = riser_stations(&walk, spec);
    let Some(c) = cut_riser(spec, &stations).filter(|&c| c > 0) else {
        return out;
    };
    let total = walk.length();
    let s = stations[c - 1];
    let t = kentos_num::minimum(s + spec.tread, total);
    let side = |at: f64, k: f64| {
        let (p, d) = walk.point(at);
        let n = d.perp();
        Vec2::new(p.x + n.x * half * k, p.y + n.y * half * k)
    };
    match walk.arc {
        Some(a) => {
            let turn = if a.sweep < 0.0 { -1.0 } else { 1.0 };
            for (from, k) in [(s, 1.0), (t, -1.0)] {
                out.push(piece(arc_polyline(
                    side(from, k),
                    side(total, k),
                    crate::geom::bulge::bulge_of_sweep(turn * (total - from) / a.r),
                )));
            }
        }
        None => {
            // The band's mitred sides past the cut; a side starting at a turn starts at its mitre.
            let ring = band(pts, half);
            let n = pts.len();
            let mut l = vec![match walk.at.iter().position(|a| (a - s).abs() <= EPS) {
                Some(i) => ring[i],
                None => riser_ends(&walk, spec, s).0,
            }];
            let mut r = vec![match walk.at.iter().position(|a| (a - t).abs() <= EPS) {
                Some(i) => ring[2 * n - 1 - i],
                None => riser_ends(&walk, spec, t).1,
            }];
            for i in 0..n {
                if walk.at[i] > s + EPS {
                    l.push(ring[i]);
                }
                if walk.at[i] > t + EPS {
                    r.push(ring[2 * n - 1 - i]);
                }
            }
            out.push(piece(polyline(l)));
            out.push(piece(polyline(r)));
            for (a, b) in stair_landings(&walk, spec) {
                for x in [a, b] {
                    if x > t + EPS && x < total - EPS {
                        out.push(piece(across(&walk, x, half)));
                    }
                }
            }
        }
    }
    out.push(piece(line(side(total, 1.0), side(total, -1.0))));
    out.push(piece(line(
        riser_ends(&walk, spec, s).0,
        riser_ends(&walk, spec, t).1,
    )));
    for &x in &stations[c..] {
        out.push(piece(riser_line(&walk, spec, x)));
    }
    for (shape, over) in stair_railing_arcs(pts, spec) {
        if over && level != Level::Simple {
            out.push(piece(shape));
        }
    }
    for (line, over) in stair_railings(pts, spec) {
        if over && level != Level::Simple {
            out.push(piece(polyline(line)));
        }
    }
    for shape in arrow(&walk, s, total, scale) {
        out.push(piece(shape));
    }
    post_piece(&walk, spec, &mut out);
    out
}

/// A stair measured (docs/adr/0724 §5).
#[derive(Clone, Debug, PartialEq)]
pub struct StairMeasure {
    /// Its walking line's length, its landings in.
    pub length: f64,
    /// Its landings, those a tread apart made one.
    pub landings: usize,
    /// Its band's plan area: the polygon of [`band`], mitred at its turns; a curved stair's ring sector.
    pub area: f64,
    /// Its railings' lines' length.
    pub railing_length: f64,
    /// A curved stair's tread at its inner side (its walking line in its middle); none for a straight one.
    pub inner_tread: Option<f64>,
    /// A curved stair's walking line's radius; none for a straight one.
    pub radius: Option<f64>,
}

/// A stair's lengths, landings, plan area and railings (docs/adr/0724 §5).
pub fn stair_measure(pts: &[Vec2], spec: &StairSpec) -> StairMeasure {
    let walk = Walk::curved(pts, spec.bulge);
    let half = spec.width / 2.0;
    match walk.arc {
        Some(a) => {
            let turn = if a.sweep < 0.0 { -1.0 } else { 1.0 };
            let off = kentos_num::maximum(half - RAILING_INSET, 0.0);
            let side = |k: f64| a.sweep.abs() * (a.r - turn * k * off);
            let railing_length = spec.railings.map_or(0.0, |r| {
                (if r.left() { side(1.0) } else { 0.0 })
                    + (if r.right() { side(-1.0) } else { 0.0 })
            });
            StairMeasure {
                length: walk.length(),
                landings: 0,
                area: a.sweep.abs() * a.r * spec.width,
                railing_length,
                inner_tread: Some(spec.tread * (a.r - half) / a.r),
                radius: Some(a.r),
            }
        }
        None => {
            let ring = band(pts, half);
            let twice: f64 = 2.0 * crate::geometry::ring_area(&ring);
            let railing_length = stair_railings(pts, spec)
                .iter()
                .map(|(line, _)| {
                    line.windows(2)
                        .map(|w| hypot(w[1].x - w[0].x, w[1].y - w[0].y))
                        .sum::<f64>()
                })
                .sum();
            StairMeasure {
                length: walk.length(),
                landings: stair_landings(&walk, spec).len(),
                area: (twice / 2.0).abs(),
                railing_length,
                inner_tread: None,
                radius: None,
            }
        }
    }
}

/// A stair's pieces at 1:`scale`: its band, its landings' edges, its risers (dashed past its cut), the cut line, its
/// railings (dashed past the cut), the arrow, its centre post and the numbers below the cut.
pub fn stair_pieces(pts: &[Vec2], spec: &StairSpec, scale: f64) -> Vec<Piece> {
    stair_pieces_at(pts, spec, scale, Level::Whole)
}

/// A stair's risers and their size as a construction plan writes them (Mimarlar Odası, §14.5.3 q: "basamak adedi …
/// ve rıht yüksekliği yazılır"): 11 × 17.5/28, its risers, their height and its tread in centimetres; before its
/// first riser, along its walking line, upright.
pub(super) fn stair_words(walk: &Walk, spec: &StairSpec, scale: f64) -> Shape {
    let h = LABEL_MM * scale / 1000.0;
    let (p, d) = walk.point(0.0);
    // Read from the left or from below: a run to the left or down is written turned round, from its start outward.
    let back = d.x < -EPS || (d.x.abs() <= EPS && d.y < 0.0);
    let turn = (atan2(d.y, d.x) * 180.0 / PI + if back { 180.0 } else { 0.0 }).rem_euclid(360.0);
    let align = if back {
        TextAlign::MiddleLeft
    } else {
        TextAlign::MiddleRight
    };
    let words = format!(
        "{} × {}/{}",
        fixed(round_half_up(spec.risers), 0),
        centimetres(spec.riser_height),
        centimetres(spec.tread)
    );
    let mut shape = text(
        Vec2::new(p.x - d.x * h * 0.8, p.y - d.y * h * 0.8),
        words,
        h,
        align,
    );
    if let Shape::Text { rotation, .. } = &mut shape {
        *rotation = turn;
    }
    shape
}

/// [`stair_pieces`] at `level` (docs/adr/8011): beyond 1:150 without its railings and its treads' numbers, from 1:50
/// with its risers and treads in words.
pub(super) fn stair_pieces_at(
    pts: &[Vec2],
    spec: &StairSpec,
    scale: f64,
    level: Level,
) -> Vec<Piece> {
    if spec.upper {
        return stair_upper_pieces_at(pts, spec, scale, level);
    }
    let mut out = Vec::new();
    if pts.len() < 2 {
        return out;
    }
    let walk = Walk::curved(pts, spec.bulge);
    let half = spec.width / 2.0;
    out.push(piece(stair_band(pts, spec)));
    for (a, b) in stair_landings(&walk, spec) {
        out.push(piece(across(&walk, a, half)));
        out.push(piece(across(&walk, b, half)));
    }
    let (stations, _) = riser_stations(&walk, spec);
    let cut = cut_riser(spec, &stations);
    let shown = cut.unwrap_or(stations.len());
    for (i, &s) in stations.iter().enumerate() {
        let mut riser = piece(riser_line(&walk, spec, s));
        if i >= shown {
            // Above the cut plane (docs/adr/0704 §3): dashed, as plans draw what lies over it.
            riser.stroke.line_type = Some("dashed".into());
        }
        out.push(riser);
    }
    let end = match cut {
        Some(c) if c > 0 => {
            let s = stations[c - 1];
            let t = kentos_num::minimum(s + spec.tread, walk.length());
            // From its riser's left end to the right end of the next one's place (a balanced turn's risers slant).
            out.push(piece(line(
                riser_ends(&walk, spec, s).0,
                riser_ends(&walk, spec, t).1,
            )));
            s
        }
        _ => walk.length(),
    };
    if level != Level::Simple {
        for (shape, over) in stair_railing_arcs(pts, spec) {
            let mut p = piece(shape);
            if over {
                p.stroke.line_type = Some("dashed".into());
            }
            out.push(p);
        }
        railing_pieces(&mut out, stair_railings(pts, spec));
    }
    for s in arrow(&walk, 0.0, end, scale) {
        out.push(piece(s));
    }
    post_piece(&walk, spec, &mut out);
    if level == Level::Construction {
        out.push(piece(stair_words(&walk, spec, scale)));
    }
    if spec.numbering && level != Level::Simple {
        let h = NUMBER_MM * scale / 1000.0;
        for (i, &s) in stations[..shown].iter().enumerate() {
            let mid = s + spec.tread / 2.0;
            if mid > walk.length() + EPS {
                continue;
            }
            let (p, d) = walk.point(mid);
            let n = d.perp();
            let at = Vec2::new(p.x + n.x * half / 2.0, p.y + n.y * half / 2.0);
            out.push(piece(text(
                at,
                (i + 1).to_string(),
                h,
                TextAlign::MiddleCenter,
            )));
        }
    }
    out
}

/// A level written as the drawing shows it: its sign and two decimals (“+0.45”, “-0.30”, “+0.00”).
pub fn level_text(v: f64) -> String {
    let t = fixed(v.abs(), 2);
    if v < 0.0 && t != "0.00" {
        format!("-{t}")
    } else {
        format!("+{t}")
    }
}

/// A ramp's landings (docs/adr/0705 §1): the walking line's at its turns, overlapping ones made one so that a short
/// middle flight's landings are not counted twice.
pub fn ramp_landings(walk: &Walk, spec: &RampSpec) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = Vec::new();
    for (a, b) in walk.landings(spec.landing()) {
        match out.last_mut() {
            Some(last) if a < last.1 + EPS => last.1 = kentos_num::maximum(last.1, b),
            _ => out.push((a, b)),
        }
    }
    out
}

/// A ramp's sloped length: its walking line less its landings.
pub fn ramp_run(walk: &Walk, spec: &RampSpec) -> f64 {
    let land: f64 = ramp_landings(walk, spec).iter().map(|(a, b)| b - a).sum();
    walk.length() - land
}

/// A ramp's sloped runs' lengths in order (docs/adr/0723 §4): between its start, its landings and its end, those of
/// no length left out.
pub fn ramp_runs(walk: &Walk, spec: &RampSpec) -> Vec<(f64, f64)> {
    let length = walk.length();
    let mut out = Vec::new();
    let mut start = 0.0;
    for (a, b) in ramp_landings(walk, spec)
        .into_iter()
        .chain(std::iter::once((length, length)))
    {
        if a - start > EPS {
            out.push((start, a));
        }
        start = b;
    }
    out
}

/// The inner points where a walking line turns (its direction changes; a straight corner, as `maxRun` adds, does not).
pub fn turn_points(pts: &[Vec2]) -> Vec<usize> {
    (1..pts.len().saturating_sub(1))
        .filter(|&k| {
            let (a, b, c) = (pts[k - 1], pts[k], pts[k + 1]);
            let (u, v) = (
                unit(Vec2::new(b.x - a.x, b.y - a.y)),
                unit(Vec2::new(c.x - b.x, c.y - b.y)),
            );
            (u.x * v.y - u.y * v.x).abs() > 1e-9 || u.x * v.x + u.y * v.y < 0.0
        })
        .collect()
}

/// A ramp measured (docs/adr/0723 §3).
#[derive(Clone, Debug, PartialEq)]
pub struct RampMeasure {
    /// Its centre line's length, its landings in.
    pub length: f64,
    /// Its sloped runs' length: its centre line less its landings.
    pub run: f64,
    /// Its landings, those that touch made one.
    pub landings: usize,
    /// Its band's plan area: the polygon of [`band`], mitred at its turns.
    pub area: f64,
    /// Its railings' lines' length ([`ramp_railings`]).
    pub railing_length: f64,
}

/// A ramp's lengths, landings, plan area and railings (docs/adr/0723 §3).
pub fn ramp_measure(pts: &[Vec2], spec: &RampSpec) -> RampMeasure {
    let walk = Walk::of(pts);
    let ring = band(pts, spec.width / 2.0);
    let twice: f64 = 2.0 * crate::geometry::ring_area(&ring);
    let railing_length = ramp_railings(pts, spec)
        .iter()
        .map(|(line, _)| {
            line.windows(2)
                .map(|w| hypot(w[1].x - w[0].x, w[1].y - w[0].y))
                .sum::<f64>()
        })
        .sum();
    RampMeasure {
        length: walk.length(),
        run: ramp_run(&walk, spec),
        landings: ramp_landings(&walk, spec).len(),
        area: (twice / 2.0).abs(),
        railing_length,
    }
}

/// A ramp's line with a landing wherever a sloped run would be longer than `max_run` (docs/adr/0723 §1): a straight
/// corner `max_run` and half a landing past the run's start, the landing (`spec.landing()`) centred on it as at every
/// turn. With `fit` the last point is moved again after each landing so the sloped length stays its rise over its
/// slope. Unchanged when `max_run` is not positive or when no run is too long; at most 1000 corners are added.
pub fn ramp_with_landings(pts: &[Vec2], spec: &RampSpec, max_run: f64, fit: bool) -> Vec<Vec2> {
    let mut pts = pts.to_vec();
    if !(max_run > 0.0) || !max_run.is_finite() || pts.len() < 2 {
        return pts;
    }
    let half = spec.landing() / 2.0;
    for _ in 0..1000 {
        if fit && let Some(end) = ramp_fit_end(&pts, spec) {
            let n = pts.len();
            pts[n - 1] = end;
        }
        let walk = Walk::of(&pts);
        let length = walk.length();
        let lands = ramp_landings(&walk, spec);
        let mut start = 0.0;
        let mut cut = None;
        for (a, b) in lands
            .iter()
            .copied()
            .chain(std::iter::once((length, length)))
        {
            if a - start > max_run + EPS && start + max_run + half < a - EPS {
                cut = Some(start + max_run + half);
                break;
            }
            start = b;
        }
        let Some(at) = cut else { break };
        let (p, _) = walk.point(at);
        let k = walk
            .at
            .iter()
            .position(|&c| c > at)
            .unwrap_or(pts.len() - 1);
        pts.insert(k.max(1), p);
    }
    pts
}

/// Where a ramp's line ends for its sloped length to be its rise over its slope (docs/adr/0705 §1, `fit`): its last
/// point moved along its last segment. None without a slope or a rise, or when that length is used up before the
/// last segment's landing ends.
pub fn ramp_fit_end(pts: &[Vec2], spec: &RampSpec) -> Option<Vec2> {
    let n = pts.len();
    let slope = spec.slope?;
    if n < 2 || !(slope > 0.0) || spec.rise == 0.0 || !spec.rise.is_finite() {
        return None;
    }
    let run = spec.rise.abs() / (slope / 100.0);
    let (prev, last) = (pts[n - 2], pts[n - 1]);
    let d = unit(Vec2::new(last.x - prev.x, last.y - prev.y));
    if d.x == 0.0 && d.y == 0.0 {
        return None;
    }
    let start = Walk::of(&pts[..n - 1]).length();
    // Far enough for the sloped length past every landing: the line's end cuts no landing short.
    let reach = run + n as f64 * spec.landing() + start;
    let mut far = pts.to_vec();
    far[n - 1] = Vec2::new(prev.x + d.x * reach, prev.y + d.y * reach);
    let lands = ramp_landings(&Walk::of(&far), spec);
    let landed: f64 = lands.iter().map(|(a, b)| b - a).sum();
    let total = run + landed;
    let past = lands.last().map_or(0.0, |l| l.1);
    if total - start <= EPS || total < past - EPS {
        return None;
    }
    let t = total - start;
    Some(Vec2::new(prev.x + d.x * t, prev.y + d.y * t))
}

/// A ramp's pieces at 1:`scale`: its band, its landings' edges, its railings, the arrow up it, its slope beside the
/// arrow and its levels at its ends.
pub fn ramp_pieces(pts: &[Vec2], spec: &RampSpec, scale: f64) -> Vec<Piece> {
    ramp_pieces_at(pts, spec, scale, Level::Whole)
}

/// [`ramp_pieces`] at `level`: beyond 1:150 without its railings (docs/adr/8011).
pub(super) fn ramp_pieces_at(
    pts: &[Vec2],
    spec: &RampSpec,
    scale: f64,
    level: Level,
) -> Vec<Piece> {
    let mut out = Vec::new();
    if pts.len() < 2 {
        return out;
    }
    let walk = Walk::of(pts);
    let half = spec.width / 2.0;
    out.push(piece(polygon(band(pts, half))));
    for (a, b) in ramp_landings(&walk, spec) {
        out.push(piece(across(&walk, a, half)));
        out.push(piece(across(&walk, b, half)));
    }
    if level != Level::Simple {
        railing_pieces(&mut out, ramp_railings(pts, spec));
    }
    for s in arrow(&walk, 0.0, walk.length(), scale) {
        out.push(piece(s));
    }
    let h = LABEL_MM * scale / 1000.0;
    // Its slope as drawn (docs/adr/0723 §5): beside its arrow, on its left, at its longest sloped run's middle.
    let run = ramp_run(&walk, spec);
    if run > EPS && spec.rise != 0.0 {
        let mut longest: Option<(f64, f64)> = None;
        for (a, b) in ramp_runs(&walk, spec) {
            if longest.is_none_or(|(x, y)| b - a > y - x + EPS) {
                longest = Some((a, b));
            }
        }
        if let Some((a, b)) = longest {
            let (p, d) = walk.point((a + b) / 2.0);
            let n = d.perp();
            // Inside the band when it fits there, else beside it (docs/adr/8011): at 1:200 a 1.2 m ramp's band is no
            // wider than its words, which sat on its edge.
            let off = if 1.7 * h <= half {
                1.2 * h
            } else {
                half + 0.8 * h
            };
            out.push(piece(text(
                Vec2::new(p.x + n.x * off, p.y + n.y * off),
                format!("%{}", fixed(spec.rise.abs() / run * 100.0, 2)),
                h,
                TextAlign::MiddleCenter,
            )));
        }
    }
    let base = spec.base.unwrap_or(0.0);
    let (p0, d0) = walk.point(0.0);
    let (p1, d1) = walk.point(walk.length());
    out.push(piece(text(
        Vec2::new(p0.x - d0.x * h * 1.5, p0.y - d0.y * h * 1.5),
        level_text(base),
        h,
        TextAlign::MiddleCenter,
    )));
    out.push(piece(text(
        Vec2::new(p1.x + d1.x * h * 1.5, p1.y + d1.y * h * 1.5),
        level_text(base + spec.rise),
        h,
        TextAlign::MiddleCenter,
    )));
    out
}

// ── Checks ──────────────────────────────────────────────────────────────────────────────────────────────────────

/// What a stair's or ramp's fields do not fit: a code (the commands' warning) and its words.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub code: &'static str,
    pub words: String,
}

/// A stair's checks (docs/adr/0343 §2): too short a walking line, too long one, the step rule (information only).
pub fn stair_checks(pts: &[Vec2], spec: &StairSpec) -> Vec<Check> {
    let mut out = Vec::new();
    if pts.len() < 2 {
        return out;
    }
    let walk = Walk::curved(pts, spec.bulge);
    let (stations, missing) = riser_stations(&walk, spec);
    if missing > 0 {
        out.push(Check {
            code: "stair_short",
            words: format!(
                "Yürüme çizgisi ({} m) {} rıhta yetmiyor: {missing} rıht sığmıyor. Yolu uzatın, basamağı kısaltın ya da rıht sayısını azaltın.",
                fixed(walk.length(), 2),
                spec.risers
            ),
        });
    } else if let Some(&last) = stations.last() {
        let extra = walk.length() - last;
        if extra > 1e-6 {
            out.push(Check {
                code: "stair_long",
                words: format!(
                    "Son rıhttan sonra yürüme çizgisinde {} m kalıyor; merdiven yoldan kısa.",
                    fixed(extra, 2)
                ),
            });
        }
    }
    let rule = 2.0 * spec.riser_height + spec.tread;
    if rule < STEP_RULE.0 - 1e-9 || rule > STEP_RULE.1 + 1e-9 {
        out.push(Check {
            code: "stair_step_rule",
            words: format!(
                "2 × rıht + basamak = {} m; Blondel'in oranı 0.60–0.65 m. Bu bir bilgidir, yönetmelik denetimi değildir.",
                fixed(rule, 3)
            ),
        });
    }
    out
}

/// A ramp's checks (docs/adr/0343 §2): its given slope against its rise over its sloped length.
pub fn ramp_checks(pts: &[Vec2], spec: &RampSpec) -> Vec<Check> {
    let mut out = Vec::new();
    if pts.len() < 2 {
        return out;
    }
    let run = ramp_run(&Walk::of(pts), spec);
    if run <= EPS {
        out.push(Check {
            code: "ramp_no_run",
            words: "Sahanlıklardan sonra rampanın eğimli kolu kalmıyor; yolu uzatın ya da sahanlığı kısaltın.".into(),
        });
        return out;
    }
    let actual = spec.rise / run * 100.0;
    if let Some(slope) = spec.slope
        && (slope - actual).abs() > SLOPE_TOLERANCE
    {
        out.push(Check {
            code: "ramp_slope_mismatch",
            words: format!(
                "Rampanın eğimi %{} verildi; yükseklik ve eğimli uzunlukla %{}.",
                fixed(slope, 2),
                fixed(actual, 2)
            ),
        });
    }
    out
}
