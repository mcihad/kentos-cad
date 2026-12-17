//! A point bound to a road of the zoning plan (its width sign, docs/adr/9255 §20) keeps its place along the road when
//! the road's axis changes: the same share of the road's length from its start, the same offset to its left, turned
//! with the road (its text read upright). Without its own turn kept (`symbolPlace` absent) it keeps its turn, as there
//! is no size to write one with.

use kentos_contracts::{Entity, PlanPart, Vec2};

/// A road's axis points (a line's two, a polyline's own; arcs read as chords).
pub(crate) fn axis(e: &Entity) -> Option<Vec<Vec2>> {
    if e.base().look.plan_part != Some(PlanPart::Road) {
        return None;
    }
    let pts = match e {
        Entity::Line(l) => vec![l.a, l.b],
        Entity::Polyline(p) => p.pts.iter().map(|q| Vec2 { x: q.x, y: q.y }).collect(),
        _ => return None,
    };
    (pts.len() >= 2).then_some(pts)
}

fn piece_length(a: Vec2, b: Vec2) -> f64 {
    kentos_num::hypot(b.x - a.x, b.y - a.y)
}

/// Where `p` lies by the axis `pts`: its share of the axis' length from the start of its nearest piece's foot, and its
/// offset to the axis' left there.
fn station_of(pts: &[Vec2], p: Vec2) -> Option<(f64, f64)> {
    let total: f64 = pts.windows(2).map(|w| piece_length(w[0], w[1])).sum();
    if total.is_nan() || total <= 0.0 {
        return None;
    }
    let mut run = 0.0;
    let mut best: Option<(f64, f64, f64)> = None;
    for w in pts.windows(2) {
        let d = piece_length(w[0], w[1]);
        if d > 0.0 {
            let (ux, uy) = ((w[1].x - w[0].x) / d, (w[1].y - w[0].y) / d);
            let (rx, ry) = (p.x - w[0].x, p.y - w[0].y);
            let along = (rx * ux + ry * uy).clamp(0.0, d);
            let left = ux * ry - uy * rx;
            let foot = Vec2 {
                x: w[0].x + ux * along,
                y: w[0].y + uy * along,
            };
            let gap = piece_length(foot, p);
            if best.is_none_or(|b| gap < b.0) {
                best = Some((gap, run + along, left));
            }
        }
        run += d;
    }
    best.map(|(_, s, left)| (s / total, left))
}

/// The point at `share` of the axis' length with `left` to its left, and the piece's direction there in degrees, read
/// upright (−90, 90].
fn point_at(pts: &[Vec2], share: f64, left: f64) -> Option<(Vec2, f64)> {
    let total: f64 = pts.windows(2).map(|w| piece_length(w[0], w[1])).sum();
    if total.is_nan() || total <= 0.0 {
        return None;
    }
    let mut rest = share.clamp(0.0, 1.0) * total;
    let pieces: Vec<&[Vec2]> = pts
        .windows(2)
        .filter(|w| piece_length(w[0], w[1]) > 0.0)
        .collect();
    for (i, w) in pieces.iter().enumerate() {
        let d = piece_length(w[0], w[1]);
        if rest <= d || i + 1 == pieces.len() {
            let (ux, uy) = ((w[1].x - w[0].x) / d, (w[1].y - w[0].y) / d);
            let along = rest.min(d);
            let at = Vec2 {
                x: w[0].x + ux * along - uy * left,
                y: w[0].y + uy * along + ux * left,
            };
            let mut deg = kentos_num::atan2(uy, ux) * (180.0 / std::f64::consts::PI);
            if deg > 90.0 {
                deg -= 180.0;
            } else if deg <= -90.0 {
                deg += 180.0;
            }
            return Some((at, deg));
        }
        rest -= d;
    }
    None
}

/// The bound point `sign` placed by the road `after` as it was by `before`; none when it stays.
pub(crate) fn follow(sign: &Entity, before: &[Vec2], after: &[Vec2]) -> Option<Entity> {
    let Entity::Point(pt) = sign else {
        return None;
    };
    let (share, left) = station_of(before, pt.p)?;
    let (at, deg) = point_at(after, share, left)?;
    let mut next = pt.clone();
    next.p = at;
    if let Some(place) = next.base.look.symbol_place.as_mut() {
        place.angle = deg;
    }
    (next != *pt).then_some(Entity::Point(next))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> Vec2 {
        Vec2 { x, y }
    }

    /// A sign at the middle of a north-going road stays at the middle when the road is turned to the east and made
    /// twice as long; one 2 m left of it stays 2 m left.
    #[test]
    fn a_sign_keeps_its_share_and_its_offset() {
        let before = [v(0.0, 0.0), v(0.0, 100.0)];
        let after = [v(0.0, 0.0), v(200.0, 0.0)];
        let (share, left) = station_of(&before, v(-2.0, 50.0)).expect("on the road");
        assert_eq!((share, left), (0.5, 2.0));
        let (at, deg) = point_at(&after, share, left).expect("a place");
        assert_eq!((at.x, at.y, deg), (100.0, 2.0, 0.0));
        // Going west: read upright, 0 degrees, the left now below.
        let west = [v(200.0, 0.0), v(0.0, 0.0)];
        let (at, deg) = point_at(&west, 0.5, 2.0).expect("a place");
        assert_eq!((at.x, at.y, deg), (100.0, -2.0, 0.0));
    }
}
