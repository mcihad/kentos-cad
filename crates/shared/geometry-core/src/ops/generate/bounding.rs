//! A set of points' convex hull.

use crate::predicates::orient2d;
use crate::vec2::Vec2;

/// The convex hull, counter-clockwise from its lowest point (the westmost of
/// equal ones), without points on its edges (Andrew's monotone chain over
/// (y, x), the turns exact). Fewer than three points off one line: the
/// distinct points along it (none, one, or the two ends).
pub fn convex_hull(points: &[Vec2]) -> Vec<Vec2> {
    let mut p: Vec<Vec2> = points
        .iter()
        .filter(|q| q.x.is_finite() && q.y.is_finite())
        .map(|q| Vec2::new(q.x + 0.0, q.y + 0.0))
        .collect();
    p.sort_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)));
    p.dedup();
    if p.len() < 3 {
        return p;
    }
    let chain = |seq: &mut dyn Iterator<Item = Vec2>| {
        let mut out: Vec<Vec2> = Vec::new();
        for q in seq {
            while out.len() >= 2 && orient2d(out[out.len() - 2], out[out.len() - 1], q) <= 0.0 {
                out.pop();
            }
            out.push(q);
        }
        out
    };
    let mut lower = chain(&mut p.iter().copied());
    let mut upper = chain(&mut p.iter().rev().copied());
    lower.pop();
    upper.pop();
    lower.extend(upper);
    if lower.len() < 3 {
        return vec![p[0], p[p.len() - 1]];
    }
    lower
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fixed sequence of numbers in [0, 1).
    struct Lcg(u64);

    impl Lcg {
        fn next(&mut self) -> f64 {
            self.0 = self
                .0
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1_442_695_040_888_963_407);
            ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
        }
    }

    fn sites(n: usize, seed: u64, x0: f64, y0: f64) -> Vec<Vec2> {
        let mut r = Lcg(seed);
        (0..n)
            .map(|_| Vec2::new(x0 + 100.0 * r.next(), y0 + 70.0 * r.next()))
            .collect()
    }

    #[test]
    fn hulls_leave_every_point_on_their_left() {
        for seed in [1, 2, 3] {
            let pts = sites(80, seed, 487_000.0, 4_420_000.0);
            let h = convex_hull(&pts);
            let n = h.len();
            for i in 0..n {
                let (a, b) = (h[i], h[(i + 1) % n]);
                assert!(pts.iter().all(|&p| orient2d(a, b, p) >= 0.0));
                assert!(orient2d(a, b, h[(i + 2) % n]) > 0.0, "no point on an edge");
            }
            let low = pts
                .iter()
                .copied()
                .min_by(|a, b| a.y.total_cmp(&b.y).then(a.x.total_cmp(&b.x)))
                .unwrap();
            assert_eq!(h[0], low);
        }
        assert_eq!(
            convex_hull(&[
                Vec2::new(0.0, 0.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(3.0, 3.0)
            ])
            .len(),
            2
        );
    }
}
