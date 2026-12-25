//! Rings and paths in the plane: the point farthest inside (the pole of inaccessibility), signed
//! distances and cutting to a rectangle. Rooms, walking routes, narrow places, hatches and the plan's dashes ask it.

use std::cmp::Ordering;
use std::collections::BinaryHeap;

use crate::vec2::Vec2;
use kentos_num::{maximum, minimum};

/// Whether `p` is inside the rings (even-odd: holes are rings too).
pub fn inside_rings(p: Vec2, rings: &[Vec<Vec2>]) -> bool {
    crate::geometry::point_in_rings(p, rings)
}

/// The distance from `p` to the segment `a`–`b`, squared.
pub fn segment_distance2(p: Vec2, a: Vec2, b: Vec2) -> f64 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let (mut x, mut y) = (a.x, a.y);
    if dx != 0.0 || dy != 0.0 {
        let t = ((p.x - a.x) * dx + (p.y - a.y) * dy) / (dx * dx + dy * dy);
        if t > 1.0 {
            x = b.x;
            y = b.y;
        } else if t > 0.0 {
            x += dx * t;
            y += dy * t;
        }
    }
    let (ex, ey) = (p.x - x, p.y - y);
    ex * ex + ey * ey
}

/// The distance from `p` to the nearest edge of the rings, negative outside them: the distances and
/// the crossings (`inside_rings`'s) in one walk round the edges.
pub fn signed_distance(p: Vec2, rings: &[Vec<Vec2>]) -> f64 {
    let mut least = f64::INFINITY;
    let mut inside = false;
    for ring in rings {
        let n = ring.len();
        if n < 2 {
            continue;
        }
        let crossings = n >= 3;
        let mut j = n - 1;
        for i in 0..n {
            let (a, b) = (ring[i], ring[j]);
            least = minimum(least, segment_distance2(p, a, b));
            if crossings && crate::geometry::ray_crosses(p, a, b) {
                inside = !inside;
            }
            j = i;
        }
    }
    let d = least.sqrt();
    if inside { d } else { -d }
}

/// One side of the clipping rectangle: which points it keeps, where an edge crosses it, and where it is.
type ClipEdge = (fn(Vec2, f64) -> bool, fn(Vec2, Vec2, f64) -> Vec2, f64);

/// A ring cut to the rectangle `[x0, x1] × [y0, y1]` (Sutherland and
/// Hodgman's, edge by edge: left, right, bottom, top). An area whose rings
/// are cut so is the area cut so (even-odd); its edges along the rectangle
/// are edges of the cut ring.
pub fn clip_ring(ring: &[Vec2], r: [f64; 4]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = ring.to_vec();
    let edges: [ClipEdge; 4] = [
        (|p, x| p.x >= x, |a, b, x| cut_x(a, b, x), r[0]),
        (|p, x| p.x <= x, |a, b, x| cut_x(a, b, x), r[2]),
        (|p, y| p.y >= y, |a, b, y| cut_y(a, b, y), r[1]),
        (|p, y| p.y <= y, |a, b, y| cut_y(a, b, y), r[3]),
    ];
    for (keep, cut, at) in edges {
        let input = std::mem::take(&mut out);
        let n = input.len();
        if n == 0 {
            break;
        }
        let mut prev = input[n - 1];
        for &p in &input {
            let (inp, inq) = (keep(p, at), keep(prev, at));
            if inp {
                if !inq {
                    out.push(cut(prev, p, at));
                }
                out.push(p);
            } else if inq {
                out.push(cut(prev, p, at));
            }
            prev = p;
        }
    }
    out
}

fn cut_x(a: Vec2, b: Vec2, x: f64) -> Vec2 {
    let t = (x - a.x) / (b.x - a.x);
    Vec2::new(x, a.y + (b.y - a.y) * t)
}

fn cut_y(a: Vec2, b: Vec2, y: f64) -> Vec2 {
    let t = (y - a.y) / (b.y - a.y);
    Vec2::new(a.x + (b.x - a.x) * t, y)
}

/// The pieces of a path inside the rectangle `[x0, y0, x1, y1]` (each
/// segment cut by Liang and Barsky's rule), in the path's order.
pub fn clip_path(pts: &[Vec2], r: [f64; 4]) -> Vec<Vec<Vec2>> {
    let mut pieces: Vec<Vec<Vec2>> = Vec::new();
    let mut open = false;
    for w in pts.windows(2) {
        let (a, b) = (w[0], w[1]);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let (mut t0, mut t1) = (0.0f64, 1.0f64);
        let mut ok = true;
        for (p, q) in [
            (-dx, a.x - r[0]),
            (dx, r[2] - a.x),
            (-dy, a.y - r[1]),
            (dy, r[3] - a.y),
        ] {
            if p == 0.0 {
                if q < 0.0 {
                    ok = false;
                    break;
                }
            } else {
                let t = q / p;
                if p < 0.0 {
                    t0 = maximum(t0, t);
                } else {
                    t1 = minimum(t1, t);
                }
            }
        }
        if !ok || t0 > t1 {
            open = false;
            continue;
        }
        let s = Vec2::new(a.x + dx * t0, a.y + dy * t0);
        let e = Vec2::new(a.x + dx * t1, a.y + dy * t1);
        match pieces.last_mut() {
            Some(piece) if open && t0 <= 0.0 => piece.push(e),
            _ => pieces.push(vec![s, e]),
        }
        open = t1 >= 1.0;
    }
    pieces.retain(|p| p.len() >= 2);
    pieces
}

/// A cell of the pole's search: its middle, half its side, the distance from
/// its middle to the area's edge (negative outside) and the most any point of
/// it can have.
#[derive(Clone, Copy, Debug)]
struct Cell {
    c: Vec2,
    h: f64,
    d: f64,
    max: f64,
    /// When it was made: equal cells are taken first in, first out.
    seq: u64,
}

impl Cell {
    fn new(c: Vec2, h: f64, rings: &[Vec<Vec2>], seq: u64) -> Cell {
        let d = signed_distance(c, rings);
        Cell {
            c,
            h,
            d,
            max: d + h * std::f64::consts::SQRT_2,
            seq,
        }
    }
}

impl PartialEq for Cell {
    fn eq(&self, o: &Self) -> bool {
        self.cmp(o) == Ordering::Equal
    }
}

impl Eq for Cell {}

impl PartialOrd for Cell {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

impl Ord for Cell {
    /// The greater potential first, then the earlier made.
    fn cmp(&self, o: &Self) -> Ordering {
        self.max
            .total_cmp(&o.max)
            .then_with(|| o.seq.cmp(&self.seq))
    }
}

/// The point inside the rings farthest from their edges (the pole of
/// inaccessibility) to within `precision`, and its
/// distance; the first ring is the outline. None for an outline of fewer
/// than three points or no area.
pub fn pole(rings: &[Vec<Vec2>], precision: f64) -> Option<(Vec2, f64)> {
    let outer = rings.first().filter(|r| r.len() >= 3)?;
    let (mut x0, mut y0, mut x1, mut y1) = (
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    );
    for p in outer {
        x0 = minimum(x0, p.x);
        y0 = minimum(y0, p.y);
        x1 = maximum(x1, p.x);
        y1 = maximum(y1, p.y);
    }
    let (w, h) = (x1 - x0, y1 - y0);
    let size = minimum(w, h);
    if !(size > 0.0) {
        return None;
    }
    let mut seq = 0u64;
    let mut make = |c: Vec2, h: f64| {
        seq += 1;
        Cell::new(c, h, rings, seq)
    };
    let mut queue = BinaryHeap::with_capacity(64);
    let half = size / 2.0;
    let mut x = x0;
    while x < x1 {
        let mut y = y0;
        while y < y1 {
            queue.push(make(Vec2::new(x + half, y + half), half));
            y += size;
        }
        x += size;
    }
    // The outline's centroid first, then the box's middle if it is better.
    let mut best = make(centroid(outer), 0.0);
    let middle = make(Vec2::new(x0 + w / 2.0, y0 + h / 2.0), 0.0);
    if middle.d > best.d {
        best = middle;
    }
    while let Some(cell) = queue.pop() {
        if cell.d > best.d {
            best = cell;
        }
        if cell.max - best.d <= precision {
            continue;
        }
        let h = cell.h / 2.0;
        for (sx, sy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let child = make(Vec2::new(cell.c.x + sx * h, cell.c.y + sy * h), h);
            // One that cannot pass the best (its distance at most its potential, the best only grows)
            // would be taken out and dropped: it is dropped now, its turn kept by the others.
            if child.max > best.d {
                queue.push(child);
            }
        }
    }
    (best.d > 0.0).then_some((best.c, best.d))
}

/// A ring's centroid by its area (the first point when it has none). Coordinates are taken from the first point: summed
/// from raw map coordinates the products cancel away metres (docs/adr/9401 §9.4).
fn centroid(ring: &[Vec2]) -> Vec2 {
    let (mut area, mut x, mut y) = (0.0, 0.0, 0.0);
    let n = ring.len();
    if n == 0 {
        return Vec2::default();
    }
    let o = ring[0];
    let mut j = n - 1;
    for i in 0..n {
        let (a, b) = (
            Vec2::new(ring[i].x - o.x, ring[i].y - o.y),
            Vec2::new(ring[j].x - o.x, ring[j].y - o.y),
        );
        let f = a.x * b.y - b.x * a.y;
        x += (a.x + b.x) * f;
        y += (a.y + b.y) * f;
        area += f * 3.0;
        j = i;
    }
    if area == 0.0 {
        return ring[0];
    }
    Vec2::new(o.x + x / area, o.y + y / area)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(x: f64, y: f64) -> Vec2 {
        Vec2::new(x, y)
    }

    #[test]
    fn the_pole_of_an_l_is_in_its_wider_arm() {
        let l = vec![
            p(0.0, 0.0),
            p(100.0, 0.0),
            p(100.0, 20.0),
            p(20.0, 20.0),
            p(20.0, 100.0),
            p(0.0, 100.0),
        ];
        let (c, d) = pole(std::slice::from_ref(&l), 0.5).unwrap();
        assert!(inside_rings(c, &[l]));
        // The largest circle touches the two outer walls and the inner corner: c = 20√2 / (1 + √2).
        let best = 20.0 * std::f64::consts::SQRT_2 / (1.0 + std::f64::consts::SQRT_2);
        assert!(
            (d - best).abs() < 0.5 && (c.x - best).abs() < 1.0 && (c.y - best).abs() < 1.0,
            "{c:?} {d}"
        );
    }

    #[test]
    fn a_path_cut_to_a_rectangle_keeps_its_inside_pieces() {
        let path = [
            p(-10.0, 5.0),
            p(5.0, 5.0),
            p(5.0, 20.0),
            p(8.0, 20.0),
            p(8.0, 5.0),
            p(20.0, 5.0),
        ];
        let pieces = clip_path(&path, [0.0, 0.0, 10.0, 10.0]);
        assert_eq!(pieces.len(), 2);
        assert_eq!(pieces[0], vec![p(0.0, 5.0), p(5.0, 5.0), p(5.0, 10.0)]);
        assert_eq!(pieces[1], vec![p(8.0, 10.0), p(8.0, 5.0), p(10.0, 5.0)]);
    }
}
