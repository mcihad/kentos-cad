//! Kutu yöntemi (docs/adr/9255 §51; the research note's recipe, `docs/research/2026-12-16-imar-plani-dunya-araclari.md`
//! §11.4): a large or irregular block laid out in parcels by halving it again and again across its rotated box of
//! least area. Deterministic: the same block gives the same parcels (no random shift, a plan is a document).
//!
//! 1. A piece of at least twice the target area is cut across its box's longer side, through the box's centre.
//! 2. When either half would front no road by at least the least frontage, the cut turns a quarter (along the longer
//!    side); when that fails too, the piece stays whole.
//! 3. The pieces are taken first come, first cut (a queue), so the halves of one cut stay side by side.

use std::collections::VecDeque;

use crate::geom::arrangement::{Area, Source};
use crate::geom::intersect::Edge;
use crate::geom::region::{net_area, split_area};
use crate::ops::generate::bounding::{Bound, convex_hull, min_area_box};
use crate::vec2::Vec2;
use kentos_num::hypot;

/// The most parcels a block is cut into.
pub const MOST: usize = 500;
/// How near a piece's edge must lie to a front to run along it, m.
const ON: f64 = 1e-6;

fn seg_distance(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    crate::geometry::dist_to_segment(p, a, b)
}

/// How long `a`'s outer ring runs along the road `fronts` (segments of the block's edges that face a road), m.
pub fn road_frontage(a: &Area, fronts: &[(Vec2, Vec2)]) -> f64 {
    let pts = a.outer.pts.as_slice();
    let n = pts.len();
    (0..n)
        .filter(|i| {
            a.outer
                .bulges
                .as_ref()
                .is_none_or(|b| b.get(*i).is_none_or(|v| *v == 0.0))
        })
        .map(|i| (pts[i], pts[(i + 1) % n]))
        .filter(|(p, q)| {
            fronts
                .iter()
                .any(|(a, b)| seg_distance(*p, *a, *b) <= ON && seg_distance(*q, *a, *b) <= ON)
        })
        .map(|(p, q)| hypot(q.x - p.x, q.y - p.y))
        .sum()
}

/// The piece cut by the line through `c` along `d` into its two halves; none unless it makes exactly two.
fn halves(piece: &Area, c: Vec2, d: Vec2, reach: f64) -> Option<[Area; 2]> {
    let cut = Source {
        edges: vec![Edge::Seg {
            a: Vec2::new(c.x - d.x * reach, c.y - d.y * reach),
            b: Vec2::new(c.x + d.x * reach, c.y + d.y * reach),
        }],
        points: None,
        cut: Some(true),
        rise: None,
    };
    let mut parts: Vec<Area> = split_area(piece, &cut)
        .into_iter()
        .filter(|p| net_area(p) > 1e-6)
        .collect();
    if parts.len() != 2 {
        return None;
    }
    let second = parts.pop()?;
    let first = parts.pop()?;
    Some([first, second])
}

/// The block's parcels by the box method: `target` the area a parcel is cut down to (a piece under twice it stays),
/// `least` the road frontage each must keep.
pub fn box_parcels(block: &Area, fronts: &[(Vec2, Vec2)], target: f64, least: f64) -> Vec<Area> {
    let mut queue: VecDeque<Area> = VecDeque::from([block.clone()]);
    let mut out = Vec::new();
    while let Some(piece) = queue.pop_front() {
        if out.len() + queue.len() + 1 >= MOST || net_area(&piece) < 2.0 * target {
            out.push(piece);
            continue;
        }
        let hull = convex_hull(piece.outer.pts.as_slice());
        let Some(Bound::Rotated { ring, .. }) = min_area_box(&hull) else {
            out.push(piece);
            continue;
        };
        if ring.len() < 4 {
            out.push(piece);
            continue;
        }
        let side = |i: usize| {
            let (a, b) = (ring[i], ring[(i + 1) % 4]);
            let l = hypot(b.x - a.x, b.y - a.y);
            (Vec2::new((b.x - a.x) / l, (b.y - a.y) / l), l)
        };
        let ((u0, l0), (u1, l1)) = (side(0), side(1));
        let (long, short) = if l0 >= l1 { (u0, u1) } else { (u1, u0) };
        let c = Vec2::new((ring[0].x + ring[2].x) / 2.0, (ring[0].y + ring[2].y) / 2.0);
        let reach = l0 + l1;
        let fronted = |h: &[Area; 2]| {
            h.iter()
                .all(|p| road_frontage(p, fronts) > ON && road_frontage(p, fronts) + ON >= least)
        };
        // Across the longer side first (the cut runs along the shorter), then along it.
        match [short, long]
            .into_iter()
            .filter_map(|d| halves(&piece, c, d, reach))
            .find(fronted)
        {
            Some([a, b]) => {
                queue.push_back(a);
                queue.push_back(b);
            }
            None => out.push(piece),
        }
    }
    out
}
