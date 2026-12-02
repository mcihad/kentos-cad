//! A hatch pattern from a tile (docs/adr/9387, Seçimden desen oluştur): the lines and dots drawn in a w × h box become
//! the line families of a pattern that repeats the box edge to edge, as a PAT file writes them.
//!
//! The box repeats by the lattice (i·w, j·h). A segment repeats along its own line only when its direction is a lattice
//! vector D = (p·w, q·h), p and q whole numbers without a common factor: then the segment's copies lie on lines D apart
//! along, and the lines through all the copies are the family. With a lattice vector v = (r·w, s·h), p·s − q·r = 1, D and
//! v make the lattice's basis, so the family's next line is v on: v's part along D is the offset along, its part across
//! is w·h / |D| (the box's area over the period). The segment is drawn |D|'s first ℓ and left the rest (dashes ℓ, −(|D|
//! − ℓ)); a segment as long as the period is a whole line. A dot is a family along x, w long, h apart, one dot a period.
//! Every copy of the box's drawing is then drawn exactly once.
//!
//! A segment whose direction is no lattice vector of at most [`MAX_STEP`] steps does not repeat: it is said, not
//! turned. Its direction is matched within [`ANGLE_TOLERANCE`] radians, the float noise of a line drawn between the
//! box's grid points.

use kentos_num::{atan2, hypot};

/// The most tiles a family's period may cross, each way.
pub const MAX_STEP: i64 = 64;
/// The difference in direction, radians, a segment may have from its lattice vector.
pub const ANGLE_TOLERANCE: f64 = 1.0e-7;

/// One family of a tile's pattern, in the box's units (a PAT line): degrees, through `origin` (from the box's lower
/// left corner), each next line `offset` on (`[along, across]`), drawn as `dashes` say (none: whole).
#[derive(Clone, Debug, PartialEq)]
pub struct TileFamily {
    pub angle: f64,
    pub origin: [f64; 2],
    pub offset: [f64; 2],
    pub dashes: Vec<f64>,
}

/// Why a tile makes no pattern.
#[derive(Clone, Debug, PartialEq)]
pub enum TileProblem {
    /// The box is not a positive, finite w × h.
    Box,
    /// No segment and no dot in the box.
    Empty,
    /// The segment at this index (of those given) runs in a direction the box does not repeat along.
    NotRepeating(usize),
}

/// The families of a pattern repeating the `w` × `h` box with `segments` and `dots` drawn in it, their coordinates from
/// the box's lower left corner (segments already cut to the box). Copies of the same family are written once.
pub fn tile_families(
    w: f64,
    h: f64,
    segments: &[([f64; 2], [f64; 2])],
    dots: &[[f64; 2]],
) -> Result<Vec<TileFamily>, TileProblem> {
    if !(w.is_finite() && h.is_finite() && w > 0.0 && h > 0.0) {
        return Err(TileProblem::Box);
    }
    let mut out: Vec<TileFamily> = Vec::new();
    let mut push = |f: TileFamily| {
        if !out.contains(&f) {
            out.push(f);
        }
    };
    let mut any = false;
    for (k, &(a, b)) in segments.iter().enumerate() {
        let length = hypot(b[0] - a[0], b[1] - a[1]);
        if length == 0.0 || !length.is_finite() {
            continue;
        }
        any = true;
        // Running east, or north when straight up: p ≥ 0.
        let (a, b) = if b[0] < a[0] || (b[0] == a[0] && b[1] < a[1]) {
            (b, a)
        } else {
            (a, b)
        };
        let d = [(b[0] - a[0]) / length, (b[1] - a[1]) / length];
        let Some((p, q)) = lattice_direction(d, w, h) else {
            return Err(TileProblem::NotRepeating(k));
        };
        let big = [p as f64 * w, q as f64 * h];
        let period = hypot(big[0], big[1]);
        let (r, s) = basis_partner(p, q);
        let v = [r as f64 * w, s as f64 * h];
        let along = ((v[0] * big[0] + v[1] * big[1]) / period).rem_euclid(period);
        let across = w * h / period;
        let dashes = if length >= period * (1.0 - 1.0e-12) {
            Vec::new()
        } else {
            vec![length, -(period - length)]
        };
        push(TileFamily {
            angle: atan2(big[1], big[0]).to_degrees(),
            origin: a,
            offset: [along, across],
            dashes,
        });
    }
    for &p in dots {
        if !(p[0].is_finite() && p[1].is_finite()) {
            continue;
        }
        any = true;
        push(TileFamily {
            angle: 0.0,
            origin: p,
            offset: [0.0, h],
            dashes: vec![0.0, -w],
        });
    }
    if !any {
        return Err(TileProblem::Empty);
    }
    Ok(out)
}

/// The lattice vector (p·w, q·h) along `d` (a unit vector with x ≥ 0, y ≥ 0 when x = 0), p and q coprime, p ≥ 0.
fn lattice_direction(d: [f64; 2], w: f64, h: f64) -> Option<(i64, i64)> {
    for p in 0..=MAX_STEP {
        for q in -MAX_STEP..=MAX_STEP {
            if (p == 0 && q != 1) || gcd(p, q.abs()) != 1 {
                continue;
            }
            let v = [p as f64 * w, q as f64 * h];
            let n = hypot(v[0], v[1]);
            // The sine and cosine of the angle between them.
            let sin = (d[0] * v[1] - d[1] * v[0]) / n;
            let cos = (d[0] * v[0] + d[1] * v[1]) / n;
            if cos > 0.0 && sin.abs() <= ANGLE_TOLERANCE {
                return Some((p, q));
            }
        }
    }
    None
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 { a } else { gcd(b, a % b) }
}

/// Whole numbers (r, s) with p·s − q·r = 1, for coprime p and q.
fn basis_partner(p: i64, q: i64) -> (i64, i64) {
    // Extended Euclid: x·p + y·q = 1, then s = x and r = −y.
    let (mut old_r, mut r) = (p, q);
    let (mut old_x, mut x) = (1i64, 0i64);
    let (mut old_y, mut y) = (0i64, 1i64);
    while r != 0 {
        let k = old_r.div_euclid(r);
        (old_r, r) = (r, old_r - k * r);
        (old_x, x) = (x, old_x - k * x);
        (old_y, y) = (y, old_y - k * y);
    }
    // old_r is ±1 for coprime numbers.
    let sign = old_r.signum();
    (-old_y * sign, old_x * sign)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 1e-9
    }

    #[test]
    fn a_horizontal_line_across_the_box_is_a_whole_family_the_box_high_apart() {
        let f = tile_families(10.0, 4.0, &[([0.0, 1.0], [10.0, 1.0])], &[]).expect("a pattern");
        assert_eq!(f.len(), 1);
        assert!(close(f[0].angle, 0.0));
        assert_eq!(f[0].origin, [0.0, 1.0]);
        assert!(close(f[0].offset[0], 0.0) && close(f[0].offset[1], 4.0));
        assert!(f[0].dashes.is_empty(), "as long as the period: whole");
    }

    #[test]
    fn a_short_vertical_line_is_dashed_the_box_high() {
        let f = tile_families(10.0, 4.0, &[([2.0, 3.0], [2.0, 1.0])], &[]).expect("a pattern");
        assert!(close(f[0].angle, 90.0));
        assert_eq!(f[0].origin, [2.0, 1.0], "from its lower end");
        assert!(close(f[0].offset[1], 10.0), "lines the box wide apart");
        assert!(close(f[0].dashes[0], 2.0) && close(f[0].dashes[1], -2.0));
    }

    #[test]
    fn a_diagonal_repeats_along_its_lattice_vector() {
        // From corner to corner of a 3 × 1 box: D = (3, 1), period √10, lines 3/√10 apart.
        let f = tile_families(3.0, 1.0, &[([0.0, 0.0], [3.0, 1.0])], &[]).expect("a pattern");
        let period = 10f64.sqrt();
        assert!(close(f[0].offset[1], 3.0 / period));
        assert!(f[0].dashes.is_empty());
        // A slope of 1 in a 3 × 1 box: D = (w·1, h·3) = (3, 3), period 3√2.
        let g = tile_families(3.0, 1.0, &[([0.0, 0.0], [0.5, 0.5])], &[]).expect("a pattern");
        assert!(close(g[0].angle, 45.0));
        let period = hypot(3.0, 3.0);
        assert!(close(g[0].offset[1], 3.0 / period));
        assert!(close(g[0].dashes[0], hypot(0.5, 0.5)));
        assert!(close(g[0].dashes[0] - g[0].dashes[1], period));
    }

    #[test]
    fn every_copy_lies_on_the_family() {
        // The family's lines through the segment's start must hold its copies one box over each way.
        let (w, h) = (5.0, 2.0);
        let start = [1.0, 0.5];
        let f = tile_families(w, h, &[(start, [3.0, 1.3])], &[]).expect("a pattern");
        let t = f[0].angle.to_radians();
        let (c, s) = (kentos_num::cos(t), kentos_num::sin(t));
        let [along, across] = f[0].offset;
        let period = f[0].dashes[0] - f[0].dashes[1];
        for copy in [
            [start[0] + w, start[1]],
            [start[0], start[1] + h],
            [start[0] - w, start[1] + h],
        ] {
            let dx = [copy[0] - start[0], copy[1] - start[1]];
            // In the family's frame: across a whole number of lines; along, the line's shift plus whole periods.
            let u = dx[0] * c + dx[1] * s;
            let n = -dx[0] * s + dx[1] * c;
            let k = n / across;
            let whole = kentos_num::round_half_away(k);
            assert!(close(k, whole), "{copy:?} on a line");
            let rest = (u - whole * along) / period;
            assert!(
                (rest - kentos_num::round_half_away(rest)).abs() < 1e-9,
                "{copy:?} at a dash's start"
            );
        }
    }

    #[test]
    fn a_dot_is_one_a_box() {
        let f = tile_families(2.0, 3.0, &[], &[[1.0, 1.5]]).expect("a pattern");
        assert_eq!(f[0].dashes, vec![0.0, -2.0]);
        assert_eq!(f[0].offset, [0.0, 3.0]);
    }

    #[test]
    fn what_does_not_repeat_is_said() {
        let skew = tile_families(
            1.0,
            1.0,
            &[([0.0, 0.0], [1.0, 0.0]), ([0.0, 0.0], [1.0, 0.0001234])],
            &[],
        );
        assert_eq!(skew, Err(TileProblem::NotRepeating(1)));
        assert_eq!(tile_families(1.0, 1.0, &[], &[]), Err(TileProblem::Empty));
        assert_eq!(
            tile_families(0.0, 1.0, &[], &[[0.0, 0.0]]),
            Err(TileProblem::Box)
        );
        // The same family twice is written once.
        let twice = tile_families(
            1.0,
            1.0,
            &[([0.0, 0.5], [1.0, 0.5]), ([1.0, 0.5], [0.0, 0.5])],
            &[],
        );
        assert_eq!(twice.expect("a pattern").len(), 1);
    }
}
