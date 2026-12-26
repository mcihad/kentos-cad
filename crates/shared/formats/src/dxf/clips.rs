//! An insert's clipping as DXF keeps it (docs/adr/9502): a SPATIAL_FILTER in the insert's extension dictionary
//! (ACAD_FILTER, SPATIAL), its boundary through two matrices in the block's own coordinates. The format cuts away the
//! outside only; a clipping that keeps the outside is written as two inserts of the block, each showing one half of
//! what is round the boundary.

use kentos_contracts::{Bounds, InsertClip, Vec2};

use crate::geom::v;

/// A SPATIAL_FILTER's groups.
#[derive(Clone, Debug, PartialEq)]
pub struct Filter {
    /// Its corners (10, 20): two are a rectangle's opposite ones.
    pub ring: Vec<Vec2>,
    /// Whether it clips (71).
    pub on: bool,
    /// Whether it cuts in front of or behind the block too (72, 73).
    pub depth: bool,
    /// From the drawing to the block, and from the drawing to the boundary's plane: three rows of four, the shift last.
    pub to_block: [f64; 12],
    pub to_plane: [f64; 12],
}

pub const IDENTITY: [f64; 12] = [
    1.0, 0.0, 0.0, 0.0, //
    0.0, 1.0, 0.0, 0.0, //
    0.0, 0.0, 1.0, 0.0,
];

/// A matrix's plan part: a, c, e / b, d, f of `x' = a·x + c·y + e`, `y' = b·x + d·y + f`; none when it tilts the plan.
fn plan(m: &[f64; 12]) -> Option<[f64; 6]> {
    (m[8] == 0.0 && m[9] == 0.0 && m.iter().all(|x| x.is_finite()))
        .then(|| [m[0], m[1], m[3], m[4], m[5], m[7]])
}

impl Filter {
    /// Its boundary in the block's own coordinates, or why KentOS cannot hold it.
    pub fn boundary(&self) -> Result<Vec<Vec2>, &'static str> {
        const TILTED: &str = "kırpma sınırı eğik bir düzlemde";
        if self.depth {
            return Err("ön ya da arka düzlemle kırpıyor");
        }
        let block = plan(&self.to_block).ok_or(TILTED)?;
        let plane = plan(&self.to_plane).ok_or(TILTED)?;
        let det = plane[0] * plane[4] - plane[1] * plane[3];
        if !(det.abs() > 0.0 && det.is_finite()) {
            return Err(TILTED);
        }
        let corners = match self.ring[..] {
            [a, b] => vec![a, v(b.x, a.y), b, v(a.x, b.y)],
            _ => self.ring.clone(),
        };
        let mut ring: Vec<Vec2> = corners
            .iter()
            .map(|p| {
                let q = if self.to_plane == IDENTITY {
                    *p
                } else {
                    let (x, y) = (p.x - plane[2], p.y - plane[5]);
                    v(
                        (plane[4] * x - plane[1] * y) / det,
                        (plane[0] * y - plane[3] * x) / det,
                    )
                };
                if self.to_block == IDENTITY {
                    q
                } else {
                    v(
                        block[0] * q.x + block[1] * q.y + block[2],
                        block[3] * q.x + block[4] * q.y + block[5],
                    )
                }
            })
            .collect();
        ring.dedup();
        if ring.len() > 1 && ring.first() == ring.last() {
            ring.pop();
        }
        Ok(ring)
    }
}

/// What is round `hole` inside a box about it and `extent`, as two rings: above and below the level lines from the
/// hole's leftmost and rightmost corners to the box's sides. Neither crosses the hole or itself, the hole being a ring
/// that does not cross itself. The box is as far again round as they are wide, so a text longer than the extent says
/// stays inside.
pub fn outside(hole: &[Vec2], extent: &Bounds) -> Option<[Vec<Vec2>; 2]> {
    let mut b = *extent;
    for p in hole {
        b.min_x = kentos_num::minimum(b.min_x, p.x);
        b.min_y = kentos_num::minimum(b.min_y, p.y);
        b.max_x = kentos_num::maximum(b.max_x, p.x);
        b.max_y = kentos_num::maximum(b.max_y, p.y);
    }
    let by = kentos_num::maximum(b.max_x - b.min_x, b.max_y - b.min_y);
    if hole.len() < 3 || !(by > 0.0 && by.is_finite()) {
        return None;
    }
    let (x0, y0, x1, y1) = (b.min_x - by, b.min_y - by, b.max_x + by, b.max_y + by);
    // Counter-clockwise: from the leftmost corner the ring runs along its lower side to the rightmost one.
    let mut ring = hole.to_vec();
    let o = ring[0];
    let twice: f64 = (0..ring.len())
        .map(|i| {
            let (p, q) = (ring[i], ring[(i + 1) % hole.len()]);
            (p.x - o.x) * (q.y - o.y) - (q.x - o.x) * (p.y - o.y)
        })
        .sum();
    if twice < 0.0 {
        ring.reverse();
    }
    let at = |better: fn(f64, f64) -> bool| {
        (1..ring.len()).fold(0, |k, i| if better(ring[i].x, ring[k].x) { i } else { k })
    };
    let (left, right) = (at(|a, b| a < b), at(|a, b| a > b));
    let run = |from: usize, to: usize| -> Vec<Vec2> {
        let n = ring.len();
        (0..=(to + n - from) % n)
            .map(|k| ring[(from + k) % n])
            .collect()
    };
    let (l, r) = (ring[left], ring[right]);
    let mut below = vec![v(x0, y0), v(x1, y0), v(x1, r.y)];
    below.extend(run(left, right).into_iter().rev());
    below.push(v(x0, l.y));
    let mut above = vec![v(x1, y1), v(x0, y1), v(x0, l.y)];
    above.extend(run(right, left).into_iter().rev());
    above.push(v(x1, r.y));
    Some([above, below])
}

/// An insert's own clipping beside the one the file says (its KentOS data), as JSON: the clipping, and for one that
/// keeps the outside the block's extent its halves were made from.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Kept {
    pub clip: InsertClip,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extent: Option<Bounds>,
}

impl Kept {
    /// The boundary the file's first insert is clipped by, and the second's when the clipping keeps the outside.
    pub fn rings(&self) -> Option<(Vec<Vec2>, Option<Vec<Vec2>>)> {
        if !self.clip.inverted {
            return Some((self.clip.boundary.clone(), None));
        }
        let [above, below] = outside(&self.clip.boundary, self.extent.as_ref()?)?;
        Some((above, Some(below)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn area(ring: &[Vec2]) -> f64 {
        (0..ring.len())
            .map(|i| {
                let (p, q) = (ring[i], ring[(i + 1) % ring.len()]);
                p.x * q.y - q.x * p.y
            })
            .sum::<f64>()
            / 2.0
    }

    /// A 10 × 10 block with a 4 × 2 hole: the box is 30 × 30, the halves are its 900 − 8, and the cut runs from the
    /// hole's first leftmost and rightmost corners.
    #[test]
    fn the_outside_is_two_rings_round_the_hole() {
        let hole = [v(3.0, 4.0), v(7.0, 4.0), v(7.0, 6.0), v(3.0, 6.0)];
        let extent = Bounds {
            min_x: 0.0,
            min_y: 0.0,
            max_x: 10.0,
            max_y: 10.0,
        };
        for ring in [hole.to_vec(), hole.iter().rev().copied().collect()] {
            let [above, below] = outside(&ring, &extent).expect("halves");
            assert_eq!(area(&above) + area(&below), 900.0 - 8.0);
            assert!(area(&above) > 0.0 && area(&below) > 0.0);
            for half in [&above, &below] {
                assert!(half.contains(&v(3.0, 4.0)) || half.contains(&v(3.0, 6.0)));
            }
        }
    }

    /// An insert at (100, 50) turned a quarter and doubled, clipped in the drawing's coordinates: the drawing's
    /// (100, 50)–(96, 54) is the block's (0, 0)–(2, 2) by hand (x' = (y − 50) / 2, y' = (100 − x) / 2).
    #[test]
    fn a_boundary_in_the_drawing_comes_to_the_block() {
        let f = Filter {
            ring: vec![v(100.0, 50.0), v(96.0, 54.0)],
            on: true,
            depth: false,
            to_block: [
                0.0, 0.5, 0.0, -25.0, //
                -0.5, 0.0, 0.0, 50.0, //
                0.0, 0.0, 0.5, 0.0,
            ],
            to_plane: IDENTITY,
        };
        assert_eq!(
            f.boundary(),
            Ok(vec![v(0.0, 0.0), v(0.0, 2.0), v(2.0, 2.0), v(2.0, 0.0)])
        );
        let shifted = Filter {
            ring: vec![v(1.0, 1.0), v(3.0, 2.0)],
            to_block: IDENTITY,
            to_plane: [
                1.0, 0.0, 0.0, -10.0, //
                0.0, 1.0, 0.0, 5.0, //
                0.0, 0.0, 1.0, 0.0,
            ],
            ..f
        };
        assert_eq!(
            shifted.boundary(),
            Ok(vec![
                v(11.0, -4.0),
                v(13.0, -4.0),
                v(13.0, -3.0),
                v(11.0, -3.0)
            ])
        );
    }
}
