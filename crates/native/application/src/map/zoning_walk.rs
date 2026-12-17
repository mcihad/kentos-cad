//! Walking along the plan's roads (docs/adr/9255 §30): the distance from a dwellings' area to a facility as a person
//! walks it, for Plan analizi's walking rows when asked (`walking: network`; the crow's flight stays the default).
//!
//! The network is the plan's road axes cut where they cross or meet, each piece an edge as long as it is. A point
//! enters at the nearest point of the network, the straight way there counted (inside its own block). A facility is
//! reached from a road it fronts: a point of a piece no farther from the area than half the road's width (and
//! [`FRONT_TOLERANCE`]), that last straight way counted; never across another block. The candidates are the network's
//! nodes, the feet of the area's corners on each piece and the pieces' crossings with the area's edges (the nearest
//! point of a piece to a polygon is one of them). The shortest walks are Dijkstra's over the nodes.

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

use kentos_geometry_core::Vec2;
use kentos_geometry_core::geom::arrangement::Area;
use kentos_geometry_core::geom::intersect::seg_seg;

/// How much farther than half its road's width an area may lie from the axis and still front the road, m: a block's
/// edge is the axis offset by half the width, worked out in floating point.
pub const FRONT_TOLERANCE: f64 = 1e-3;

fn gap(a: Vec2, b: Vec2) -> f64 {
    kentos_num::hypot(b.x - a.x, b.y - a.y)
}

/// A piece's foot of `p`: its share along `a`–`b`, clamped.
fn share_of(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = dx * dx + dy * dy;
    if len2 <= 0.0 {
        return 0.0;
    }
    (((p.x - a.x) * dx + (p.y - a.y) * dy) / len2).clamp(0.0, 1.0)
}

fn at_share(a: Vec2, b: Vec2, t: f64) -> Vec2 {
    Vec2::new(a.x + (b.x - a.x) * t, a.y + (b.y - a.y) * t)
}

/// An axis piece: its ends, its nodes along it by share, and half its road's width.
type Piece = (Vec2, Vec2, Vec<(f64, usize)>, f64);

/// The plan's walking network.
pub struct Network {
    nodes: Vec<Vec2>,
    links: Vec<Vec<(usize, f64)>>,
    /// The widest half road width a node is on.
    node_half: Vec<f64>,
    /// Each axis piece: its ends, its nodes along it by share, and half its road's width.
    pieces: Vec<Piece>,
}

#[derive(PartialEq)]
struct Queued(f64, usize);

impl Eq for Queued {}

impl Ord for Queued {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .0
            .total_cmp(&self.0)
            .then_with(|| other.1.cmp(&self.1))
    }
}

impl PartialOrd for Queued {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Network {
    /// The network of the axes, each with its road's width; none without a piece.
    pub fn of(axes: &[(Vec<Vec2>, f64)]) -> Option<Network> {
        let raw: Vec<(Vec2, Vec2, f64)> = axes
            .iter()
            .flat_map(|(a, w)| a.windows(2).map(move |p| (p[0], p[1], w / 2.0)))
            .filter(|(a, b, _)| gap(*a, *b) > 0.0)
            .collect();
        if raw.is_empty() {
            return None;
        }
        let mut nodes: Vec<Vec2> = Vec::new();
        let mut by_bits: HashMap<(u64, u64), usize> = HashMap::new();
        let mut node = |p: Vec2, nodes: &mut Vec<Vec2>| -> usize {
            *by_bits
                .entry((p.x.to_bits(), p.y.to_bits()))
                .or_insert_with(|| {
                    nodes.push(p);
                    nodes.len() - 1
                })
        };
        let mut along: Vec<Vec<(f64, usize)>> = raw
            .iter()
            .map(|(a, b, _)| vec![(0.0, node(*a, &mut nodes)), (1.0, node(*b, &mut nodes))])
            .collect();
        for i in 0..raw.len() {
            for j in i + 1..raw.len() {
                let ((a, b, _), (c, d, _)) = (raw[i], raw[j]);
                if let Some(h) = seg_seg(a, b, c, d, 0.0) {
                    // A meeting at an end is the end's node; a crossing a node of both.
                    let ends = [(0.0, a), (1.0, b), (0.0, c), (1.0, d)];
                    let at = ends
                        .iter()
                        .find(|(_, e)| gap(*e, h.p) == 0.0)
                        .map_or(h.p, |(_, e)| *e);
                    let n = node(at, &mut nodes);
                    along[i].push((h.t.clamp(0.0, 1.0), n));
                    along[j].push((h.u.clamp(0.0, 1.0), n));
                }
            }
        }
        let mut links: Vec<Vec<(usize, f64)>> = vec![Vec::new(); nodes.len()];
        let mut node_half = vec![0.0_f64; nodes.len()];
        let mut pieces = Vec::with_capacity(raw.len());
        for ((a, b, half), mut list) in raw.into_iter().zip(along) {
            list.sort_by(|x, y| x.0.total_cmp(&y.0).then(x.1.cmp(&y.1)));
            list.dedup_by_key(|x| x.1);
            for w in list.windows(2) {
                let d = gap(nodes[w[0].1], nodes[w[1].1]);
                links[w[0].1].push((w[1].1, d));
                links[w[1].1].push((w[0].1, d));
            }
            for &(_, n) in &list {
                node_half[n] = node_half[n].max(half);
            }
            pieces.push((a, b, list, half));
        }
        Some(Network {
            nodes,
            links,
            node_half,
            pieces,
        })
    }

    /// The cost to reach the point at share `t` of piece `i`, from the nodes' costs `dist`.
    fn reach(&self, dist: &[f64], i: usize, t: f64) -> f64 {
        let (a, b, list, _) = &self.pieces[i];
        let q = at_share(*a, *b, t);
        list.windows(2)
            .filter(|w| w[0].0 <= t && t <= w[1].0)
            .flat_map(|w| [w[0].1, w[1].1])
            .map(|n| dist[n] + gap(self.nodes[n], q))
            .fold(f64::INFINITY, f64::min)
    }

    /// The shortest walk from `p` to the area `a`: into the network at its nearest point, along it, out to the area.
    pub fn walk(&self, p: Vec2, a: &Area, distance_to: impl Fn(&Area, Vec2) -> f64) -> f64 {
        // The entry: the nearest piece's foot.
        let Some((entry, t0)) = self
            .pieces
            .iter()
            .enumerate()
            .map(|(i, (a, b, _, _))| {
                let t = share_of(p, *a, *b);
                (i, t, gap(p, at_share(*a, *b, t)))
            })
            .min_by(|x, y| x.2.total_cmp(&y.2))
            .map(|(i, t, _)| (i, t))
        else {
            return f64::INFINITY;
        };
        let (ea, eb, elist, ehalf) = &self.pieces[entry];
        let foot = at_share(*ea, *eb, t0);
        let into = gap(p, foot);
        let mut dist = vec![f64::INFINITY; self.nodes.len()];
        let mut heap = BinaryHeap::new();
        for w in elist.windows(2).filter(|w| w[0].0 <= t0 && t0 <= w[1].0) {
            for n in [w[0].1, w[1].1] {
                let d = into + gap(foot, self.nodes[n]);
                if d < dist[n] {
                    dist[n] = d;
                    heap.push(Queued(d, n));
                }
            }
        }
        while let Some(Queued(d, n)) = heap.pop() {
            if d > dist[n] {
                continue;
            }
            for &(m, w) in &self.links[n] {
                let next = d + w;
                if next < dist[m] {
                    dist[m] = next;
                    heap.push(Queued(next, m));
                }
            }
        }
        // The way out, from a road the area fronts: the nodes, the corners' feet and the crossings with the area's
        // edges, on every piece.
        let out = |q: Vec2, half: f64| {
            let d = distance_to(a, q);
            (d <= half + FRONT_TOLERANCE).then_some(d)
        };
        let mut best = out(foot, *ehalf).map_or(f64::INFINITY, |d| into + d);
        for (n, q) in self.nodes.iter().enumerate() {
            if let Some(d) = out(*q, self.node_half[n]) {
                best = best.min(dist[n] + d);
            }
        }
        let corners: Vec<Vec2> = std::iter::once(&a.outer)
            .chain(a.holes.iter())
            .flat_map(|r| r.pts.iter().map(|q| Vec2::new(q.x, q.y)))
            .collect();
        let rings: Vec<Vec<Vec2>> = std::iter::once(&a.outer)
            .chain(a.holes.iter())
            .map(|r| r.pts.iter().map(|q| Vec2::new(q.x, q.y)).collect())
            .collect();
        for (i, (pa, pb, _, half)) in self.pieces.iter().enumerate() {
            let mut shares: Vec<f64> = corners.iter().map(|c| share_of(*c, *pa, *pb)).collect();
            for ring in &rings {
                for k in 0..ring.len() {
                    if let Some(h) = seg_seg(*pa, *pb, ring[k], ring[(k + 1) % ring.len()], 0.0) {
                        shares.push(h.t.clamp(0.0, 1.0));
                    }
                }
            }
            for t in shares {
                let q = at_share(*pa, *pb, t);
                let Some(d) = out(q, *half) else { continue };
                let mut cost = self.reach(&dist, i, t);
                if i == entry {
                    cost = cost.min(into + gap(foot, q));
                }
                best = best.min(cost + d);
            }
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use kentos_geometry_core::geom::arrangement::Ring;

    fn square(x0: f64, y0: f64, x1: f64, y1: f64) -> Area {
        let pts = vec![
            Vec2::new(x0, y0),
            Vec2::new(x1, y0),
            Vec2::new(x1, y1),
            Vec2::new(x0, y1),
        ];
        Area {
            outer: Ring {
                pts: kentos_geometry_core::coords::Coords::plane(pts),
                bulges: None,
            },
            holes: Vec::new(),
        }
    }

    /// Two parallel roads joined at one end: from the first road's far end the walk to an area by the second goes
    /// round by the join, not across.
    #[test]
    fn the_walk_goes_round_by_the_roads() {
        let axes = vec![
            (vec![Vec2::new(0.0, 0.0), Vec2::new(0.0, 100.0)], 10.0),
            (vec![Vec2::new(0.0, 100.0), Vec2::new(50.0, 100.0)], 10.0),
            (vec![Vec2::new(50.0, 100.0), Vec2::new(50.0, 0.0)], 10.0),
        ];
        let net = Network::of(&axes).expect("a network");
        // From (−5, 0): 5 into the road, 100 up, 50 across, 90 down to (50, 10), where the area's corner faces the
        // road 5 east of it.
        let park = square(55.0, -10.0, 65.0, 10.0);
        let far = |a: &Area, q: Vec2| {
            let r = &a.outer.pts;
            let (x0, x1) = (r[0].x, r[1].x);
            let (y0, y1) = (r[0].y, r[2].y);
            let dx = (x0 - q.x).max(0.0).max(q.x - x1);
            let dy = (y0 - q.y).max(0.0).max(q.y - y1);
            kentos_num::hypot(dx, dy)
        };
        let d = net.walk(Vec2::new(-5.0, 0.0), &park, far);
        assert_eq!(d, 5.0 + 100.0 + 50.0 + 90.0 + 5.0);
    }
}
