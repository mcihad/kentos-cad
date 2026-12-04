//! Yol boyunca doldur (docs/adr/9407 §6, decision 13): a path's missing Zs filled from the ones it has, by the plan
//! length along the path (an arc's along its curve):
//!
//! - a vertex between two with Zs takes the straight-line value between them; a closed path wraps round its start,
//!   and a ring with one vertex with a Z takes that Z all round (the vertex is on both sides of the rest);
//! - a vertex past the last one with a Z (before the first) of an open path follows the grade of the nearest edge
//!   with both Zs and a plan length, inside the run of vertices with Zs;
//! - what no rule reaches stays without: a path without any Z, an open path with one, the vertices between two with
//!   Zs at the same place (no length to share).
//!
//! It passes `fixtures/commands/v1/cad.shapes.edit.fill.json` (`scripts/fixtures/elevation_fill_cases.py`).

use crate::geom::bulge::bulge_arc;
use crate::ops::elevation::Elevated;
use kentos_num::hypot;

/// A path's Zs filled, how many vertices took one and how many are still without.
#[derive(Clone, Debug, PartialEq)]
pub struct Filled {
    pub zs: Vec<Option<f64>>,
    pub filled: usize,
    pub left: usize,
}

/// Each edge's plan length: a straight edge's chord, an arc's along its curve.
fn lengths(path: &Elevated) -> Vec<f64> {
    let n = path.pts.len();
    let count = if path.closed { n } else { n.saturating_sub(1) };
    (0..count)
        .map(|i| {
            let (a, b) = (path.pts[i], path.pts[(i + 1) % n]);
            match path
                .bulges
                .as_ref()
                .and_then(|v| v.get(i))
                .and_then(|&v| bulge_arc(a, b, v))
            {
                Some(arc) => arc.r * arc.sweep.abs(),
                None => hypot(b.x - a.x, b.y - a.y),
            }
        })
        .collect()
}

/// The path's Zs with the missing ones filled by the module's rules.
pub fn fill_along(path: &Elevated) -> Filled {
    let n = path.pts.len();
    let zs: Vec<Option<f64>> = (0..n).map(|i| path.zs.get(i).copied().flatten()).collect();
    fill_by(zs, &lengths(path), path.closed)
}

/// `zs` filled by the module's rules, `lengths[i]` the plan length from point `i` to the next along the path (a
/// closed one's last to its first).
fn fill_by(mut zs: Vec<Option<f64>>, lengths: &[f64], closed: bool) -> Filled {
    let n = zs.len();
    let known: Vec<usize> = (0..n).filter(|&i| zs[i].is_some()).collect();
    let before = known.len();
    let (Some(&first), Some(&last)) = (known.first(), known.last()) else {
        return Filled {
            zs,
            filled: 0,
            left: n,
        };
    };
    let given = zs.clone();
    // Between two with Zs; a closed path's last with a Z and its first, round the start (one vertex: the ring).
    let mut spans: Vec<(usize, usize)> = known.windows(2).map(|w| (w[0], w[1])).collect();
    if closed {
        spans.push((last, first));
    }
    let mut between = Vec::new();
    for (a, b) in spans {
        between.clear();
        let mut s = 0.0;
        let mut k = a;
        loop {
            s += lengths[k];
            k = (k + 1) % n;
            if k == b {
                break;
            }
            between.push((k, s));
        }
        if let (Some(za), Some(zb)) = (given[a], given[b])
            && s > 0.0
        {
            for &(k, at) in &between {
                zs[k] = Some(za + (zb - za) * (at / s));
            }
        }
    }
    if !closed {
        // Edge j's grade, when both its ends have Zs and it has a plan length.
        let grade = |zs: &[Option<f64>], j: usize| {
            let (za, zb) = (zs[j]?, zs[j + 1]?);
            (lengths[j] > 0.0).then(|| (zb - za) / lengths[j])
        };
        if let (Some(g), Some(z)) = ((first..last).rev().find_map(|j| grade(&zs, j)), zs[last]) {
            let mut s = 0.0;
            for k in last + 1..n {
                s += lengths[k - 1];
                zs[k] = Some(z + g * s);
            }
        }
        if let (Some(g), Some(z)) = ((first..last).find_map(|j| grade(&zs, j)), zs[first]) {
            let mut s = 0.0;
            for k in (0..first).rev() {
                s += lengths[k];
                zs[k] = Some(z - g * s);
            }
        }
    }
    let after = zs.iter().filter(|z| z.is_some()).count();
    Filled {
        zs,
        filled: after - before,
        left: n - after,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vec2::Vec2;

    fn path(pts: &[(f64, f64)], zs: &[Option<f64>], closed: bool) -> Elevated {
        Elevated {
            pts: pts.iter().map(|&(x, y)| Vec2::new(x, y)).collect(),
            bulges: None,
            closed,
            zs: zs.to_vec(),
        }
    }

    #[test]
    fn a_gap_takes_the_straight_line_value_by_length_not_by_count() {
        let p = path(
            &[(0.0, 0.0), (3.0, 0.0), (4.0, 0.0)],
            &[Some(8.0), None, Some(16.0)],
            false,
        );
        let f = fill_along(&p);
        assert_eq!(f.zs, [Some(8.0), Some(14.0), Some(16.0)]);
        assert_eq!((f.filled, f.left), (1, 0));
    }

    #[test]
    fn an_open_paths_ends_follow_the_nearest_edge_with_a_length() {
        // The edge (1, 2) has no plan length: the end goes on with edge (0, 1)'s grade, 2 m a metre.
        let p = path(
            &[(0.0, 0.0), (4.0, 0.0), (4.0, 0.0), (6.0, 0.0)],
            &[Some(0.0), Some(8.0), Some(9.0), None],
            false,
        );
        assert_eq!(fill_along(&p).zs[3], Some(13.0));
        let p = path(
            &[(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (8.0, 0.0)],
            &[None, None, Some(12.0), Some(4.0)],
            false,
        );
        assert_eq!(
            fill_along(&p).zs,
            [Some(20.0), Some(16.0), Some(12.0), Some(4.0)]
        );
    }

    #[test]
    fn a_ring_wraps_and_one_z_is_on_both_sides() {
        let p = path(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 6.0), (0.0, 6.0)],
            &[None, Some(10.0), None, Some(18.0)],
            true,
        );
        assert_eq!(
            fill_along(&p).zs,
            [Some(12.0), Some(10.0), Some(16.0), Some(18.0)]
        );
        let p = path(
            &[(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
            &[None, Some(7.0), None, None],
            true,
        );
        assert_eq!(fill_along(&p).zs, [Some(7.0); 4]);
    }

    #[test]
    fn what_no_rule_reaches_is_left() {
        let one = path(
            &[(0.0, 0.0), (2.0, 0.0), (4.0, 0.0)],
            &[None, Some(5.0), None],
            false,
        );
        let f = fill_along(&one);
        assert_eq!((f.filled, f.left), (0, 2));
        let none = path(&[(0.0, 0.0), (2.0, 0.0)], &[None, None], true);
        assert_eq!(fill_along(&none).left, 2);
        // Two Zs at one place with a vertex between them there too: no length to share.
        let same = path(
            &[(1.0, 1.0), (1.0, 1.0), (1.0, 1.0)],
            &[Some(1.0), None, Some(2.0)],
            false,
        );
        assert_eq!(fill_along(&same).left, 1);
    }

    #[test]
    fn an_arc_edge_counts_its_length_along_its_curve() {
        // A half circle of radius 2 (bulge 1), then 4 m straight: the middle vertex is 2π of 2π + 4 along.
        let mut p = path(
            &[(0.0, 0.0), (4.0, 0.0), (8.0, 0.0)],
            &[Some(0.0), None, Some(10.0)],
            false,
        );
        p.bulges = Some(vec![1.0, 0.0]);
        let z = fill_along(&p).zs[1].expect("filled");
        let tau = 2.0 * std::f64::consts::PI;
        assert!((z - 10.0 * tau / (tau + 4.0)).abs() < 1e-12, "{z}");
    }
}
