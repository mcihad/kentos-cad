//! A freehand selection outline as a simple ring: a hand crosses its own line where it starts and where it turns, and
//! a polygon query takes no ring that crosses itself. At each crossing the ring falls into two loops and the one with
//! the larger area stays, so the outline the hand meant is kept and its small loops and tails go.

use crate::geom::intersect::seg_seg;
use crate::geometry::{dist, signed_area};
use crate::store::polygon::ring_problem;
use crate::vec2::Vec2;

/// Points nearer than this share of the outline's size are one point.
const SAME: f64 = 1e-9;

/// The outline as a ring the polygon query takes; none when no area is left (a straight stroke, a dot).
pub fn simple_ring(path: &[Vec2]) -> Option<Vec<Vec2>> {
    let mut ring = tidy(path);
    while let Some((i, j, at)) = crossing(&ring) {
        let inner: Vec<Vec2> = std::iter::once(at)
            .chain(ring[i + 1..=j].iter().copied())
            .collect();
        let outer: Vec<Vec2> = ring[..=i]
            .iter()
            .copied()
            .chain(std::iter::once(at))
            .chain(ring[j + 1..].iter().copied())
            .collect();
        ring = tidy(if signed_area(&inner).abs() > signed_area(&outer).abs() {
            &inner
        } else {
            &outer
        });
    }
    ring_problem(&ring).is_none().then_some(ring)
}

/// The ring without repeated points and without edges that turn straight back on the one before.
fn tidy(path: &[Vec2]) -> Vec<Vec2> {
    let size = path.first().map_or(0.0, |a| {
        path.iter().map(|p| dist(*a, *p)).fold(0.0, f64::max)
    });
    let near = |a: Vec2, b: Vec2| dist(a, b) <= size * SAME;
    let mut out: Vec<Vec2> = Vec::with_capacity(path.len());
    for &p in path.iter().filter(|p| p.x.is_finite() && p.y.is_finite()) {
        if out.last().is_some_and(|q| near(*q, p)) {
            continue;
        }
        while let [.., a, b] = out.as_slice()
            && turns_back(*a, *b, p)
        {
            out.pop();
        }
        if out.last().is_none_or(|q| !near(*q, p)) {
            out.push(p);
        }
    }
    // The closing edge: the last point on the first, a spike at either end.
    loop {
        let n = out.len();
        if n < 3 {
            return out;
        }
        if near(out[0], out[n - 1]) || turns_back(out[n - 2], out[n - 1], out[0]) {
            out.pop();
        } else if turns_back(out[n - 1], out[0], out[1]) {
            out.remove(0);
        } else {
            return out;
        }
    }
}

/// Whether the edge from `b` to `c` runs straight back along the one from `a` to `b`.
fn turns_back(a: Vec2, b: Vec2, c: Vec2) -> bool {
    let cross = (b.x - a.x) * (c.y - b.y) - (b.y - a.y) * (c.x - b.x);
    let dot = (b.x - a.x) * (c.x - b.x) + (b.y - a.y) * (c.y - b.y);
    cross == 0.0 && dot < 0.0
}

/// The first two edges of the ring that meet though they do not follow each other, and where.
fn crossing(ring: &[Vec2]) -> Option<(usize, usize, Vec2)> {
    let n = ring.len();
    for i in 0..n {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        for j in i + 2..n {
            if i == 0 && j == n - 1 {
                continue;
            }
            // The tolerance `ring_problem` refuses by: what passes here passes there.
            if let Some(hit) = seg_seg(a, b, ring[j], ring[(j + 1) % n], 1e-9) {
                return Some((i, j, hit.p));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(pts: &[(f64, f64)]) -> Vec<Vec2> {
        pts.iter()
            .map(|(x, y)| Vec2::new(487_000.0 + x, 4_420_000.0 + y))
            .collect()
    }

    #[test]
    fn a_simple_outline_stays_as_drawn() {
        let square = v(&[(0.0, 0.0), (10.0, 0.0), (10.0, 10.0), (0.0, 10.0)]);
        assert_eq!(simple_ring(&square), Some(square.clone()));
        let mut closed = square.clone();
        closed.push(square[0]);
        assert_eq!(simple_ring(&closed), Some(square), "the hand came back");
    }

    #[test]
    fn the_tail_past_the_start_goes() {
        // Round a square and on over its first side: the tail outside goes, the square's area stays.
        let path = v(&[
            (0.0, 0.0),
            (10.0, 0.0),
            (10.0, 10.0),
            (0.0, 10.0),
            (0.0, 5.0),
            (3.0, -2.0),
            (4.0, -3.0),
        ]);
        let ring = simple_ring(&path).expect("a ring");
        let area = signed_area(&ring).abs();
        assert!((90.0..=100.0).contains(&area), "{area}");
        assert!(ring.iter().all(|p| p.y >= 4_420_000.0 - 1e-6), "{ring:?}");
    }

    #[test]
    fn a_figure_eight_keeps_its_larger_loop() {
        // Two triangles meeting at (4, 4): areas 16 and 4.
        let path = v(&[(0.0, 0.0), (6.0, 6.0), (6.0, 2.0), (2.0, 6.0), (0.0, 8.0)]);
        let ring = simple_ring(&path).expect("a ring");
        assert!((signed_area(&ring).abs() - 16.0).abs() < 1e-6);
    }

    #[test]
    fn a_stroke_or_a_dot_has_no_ring() {
        assert_eq!(simple_ring(&v(&[(0.0, 0.0), (5.0, 5.0), (9.0, 9.0)])), None);
        assert_eq!(simple_ring(&v(&[(0.0, 0.0), (9.0, 1.0), (0.0, 0.0)])), None);
        assert_eq!(simple_ring(&v(&[(1.0, 1.0); 5])), None);
        assert_eq!(simple_ring(&[]), None);
    }

    /// Whatever the hand scribbles, the ring is one the query takes, or none.
    #[test]
    fn any_scribble_gives_a_ring_the_query_takes() {
        let mut seed = 7_u64;
        let mut next = || {
            seed = seed.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1);
            ((seed >> 40) % 1000) as f64 / 10.0
        };
        for _ in 0..60 {
            let path: Vec<Vec2> = (0..40).map(|_| Vec2::new(next(), next())).collect();
            if let Some(ring) = simple_ring(&path) {
                assert_eq!(ring_problem(&ring), None);
            }
        }
    }
}
