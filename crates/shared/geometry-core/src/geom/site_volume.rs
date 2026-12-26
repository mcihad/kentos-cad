//! A garden's earthwork (docs/adr/8174 §5): the integral of `d = z_graded − z_natural` within a zone, cut and fill apart.
//!
//! The two grounds' triangles are laid over each other: each graded triangle clipped by each natural triangle it meets
//! gives a convex piece over which `d` is linear. The piece is fanned into triangles from its first corner; each is the
//! window that clips the zone's rings (Sutherland–Hodgman: a concave ring gives a polygon whose doubled edges along the
//! window add no area). The part is split where `d` is zero and the linear `d` integrated exactly from the part's area
//! and first moments. The outer ring turns counter-clockwise and the holes clockwise, so a hole's parts subtract.
//! Coordinates are taken from the zone's first corner: large plan coordinates keep their digits. The independent
//! reference is `scripts/fixtures/site_ground_cases.py` (`fixtures/arch/v1/site-ground.json`).

use kentos_linalg::pt2::cross_at;
use kentos_num::{maximum, maximum_of, minimum, minimum_of};

type P = [f64; 2];

/// A triangle's corners (x, y, z).
pub type Triangle = [[f64; 3]; 3];

/// A closed area in plan: its outer ring and holes, straight edges.
#[derive(Clone, Debug, PartialEq)]
pub struct Zone {
    pub outer: Vec<P>,
    pub holes: Vec<Vec<P>>,
}

/// A zone's earthwork: the area both grounds cover in it (m²), the cut (the graded ground below the natural one) and
/// the fill (m³).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Volumes {
    pub covered: f64,
    pub cut: f64,
    pub fill: f64,
}

/// A piece's corner and `d` there.
type Corner = (P, f64);

/// The earthwork of `graded` over `natural` within `zone`; each ground's triangles do not overlap in plan.
pub fn earthwork(graded: &[Triangle], natural: &[Triangle], zone: &Zone) -> Volumes {
    let mut out = Volumes::default();
    let Some(&o) = zone.outer.first() else {
        return out;
    };
    let rings = rings(zone, o);
    let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
    for p in &zone.outer {
        lo = [minimum(lo[0], p[0]), minimum(lo[1], p[1])];
        hi = [maximum(hi[0], p[0]), maximum(hi[1], p[1])];
    }
    overlay(graded, natural, |piece| {
        let off = |k: usize| {
            piece.iter().all(|(p, _)| p[k] < lo[k]) || piece.iter().all(|(p, _)| p[k] > hi[k])
        };
        if off(0) || off(1) {
            return;
        }
        let at = |i: usize| ([piece[i].0[0] - o[0], piece[i].0[1] - o[1]], piece[i].1);
        for i in 1..piece.len().saturating_sub(1) {
            add_triangle(&mut out, [at(0), at(i), at(i + 1)], &rings);
        }
    });
    out
}

/// Adds the part of the zone's `rings` inside the triangle `t`, `d` linear over it.
fn add_triangle(out: &mut Volumes, t: [Corner; 3], rings: &[Vec<P>]) {
    let [a, b, c] = t;
    let det = cross_at(a.0, b.0, c.0);
    if det <= 0.0 {
        return;
    }
    // The difference's plane over the triangle: d = gx·x + gy·y + g0.
    let (e1, e2) = (
        [b.0[0] - a.0[0], b.0[1] - a.0[1]],
        [c.0[0] - a.0[0], c.0[1] - a.0[1]],
    );
    let (d1, d2) = (b.1 - a.1, c.1 - a.1);
    let gx = (d1 * e2[1] - d2 * e1[1]) / det;
    let gy = (e1[0] * d2 - e2[0] * d1) / det;
    let g0 = a.1 - gx * a.0[0] - gy * a.0[1];
    let d = |p: P| gx * p[0] + gy * p[1] + g0;
    let integral = |part: &[P]| {
        if part.len() < 3 {
            return 0.0;
        }
        let (area, sx, sy) = moments(part);
        gx * sx + gy * sy + g0 * area
    };
    for ring in rings {
        let poly = inside(ring, [a.0, b.0, c.0]);
        if poly.is_empty() {
            continue;
        }
        out.covered += moments(&poly).0;
        out.fill += integral(&keep(&poly, &d));
        out.cut -= integral(&keep(&poly, &|p| -d(p)));
    }
}

/// The zone's rings taken from `o`: the outer counter-clockwise, the holes clockwise.
fn rings(zone: &Zone, o: P) -> Vec<Vec<P>> {
    let turned = |ring: &[P], ccw: bool| {
        let mut r: Vec<P> = ring.iter().map(|p| [p[0] - o[0], p[1] - o[1]]).collect();
        if (moments(&r).0 > 0.0) != ccw {
            r.reverse();
        }
        r
    };
    std::iter::once(turned(&zone.outer, true))
        .chain(zone.holes.iter().map(|h| turned(h, false)))
        .collect()
}

/// The area and first moments (∫x, ∫y) of a polygon, signed by its turn.
fn moments(poly: &[P]) -> (f64, f64, f64) {
    let n = poly.len();
    let (mut a, mut sx, mut sy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let w = p[0] * q[1] - q[0] * p[1];
        a += w;
        sx += (p[0] + q[0]) * w;
        sy += (p[1] + q[1]) * w;
    }
    (a / 2.0, sx / 6.0, sy / 6.0)
}

/// The part of `poly` where `f ≥ 0` (Sutherland–Hodgman against one half-plane), `f` linear.
fn keep(poly: &[P], f: &dyn Fn(P) -> f64) -> Vec<P> {
    let n = poly.len();
    let mut out = Vec::with_capacity(n + 2);
    for i in 0..n {
        let (p, q) = (poly[i], poly[(i + 1) % n]);
        let (fp, fq) = (f(p), f(q));
        if fp >= 0.0 {
            out.push(p);
        }
        if (fp >= 0.0) != (fq >= 0.0) {
            let t = fp / (fp - fq);
            out.push([p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t]);
        }
    }
    out
}

/// `poly` inside the counter-clockwise triangle `t`, one edge at a time; empty when nothing is.
fn inside(poly: &[P], t: [P; 3]) -> Vec<P> {
    let mut out = poly.to_vec();
    for k in 0..3 {
        let (a, b) = (t[k], t[(k + 1) % 3]);
        out = keep(&out, &|p| cross_at(a, b, p));
        if out.len() < 3 {
            return Vec::new();
        }
    }
    out
}

fn plan(t: &Triangle) -> [P; 3] {
    t.map(|p| [p[0], p[1]])
}

/// A triangle counter-clockwise in plan; none when it has no area.
fn ccw(t: &Triangle) -> Option<Triangle> {
    let [a, b, c] = plan(t);
    let turn = cross_at(a, b, c);
    if turn > 0.0 {
        Some(*t)
    } else if turn < 0.0 {
        Some([t[0], t[2], t[1]])
    } else {
        None
    }
}

/// The height of a triangle's plane at a place.
fn plane_z(t: &Triangle, p: P) -> f64 {
    let [a, b, c] = plan(t);
    let whole = cross_at(a, b, c);
    let wa = cross_at(p, b, c) / whole;
    let wb = cross_at(a, p, c) / whole;
    wa * t[0][2] + wb * t[1][2] + (1.0 - wa - wb) * t[2][2]
}

/// Each piece where a graded and a natural triangle overlap in plan, with `d` at its corners (counter-clockwise, convex).
fn overlay(graded: &[Triangle], natural: &[Triangle], mut visit: impl FnMut(&[Corner])) {
    let natural: Vec<Triangle> = natural.iter().filter_map(ccw).collect();
    if natural.is_empty() {
        return;
    }
    let grid = Grid::new(&natural);
    // The last graded triangle each natural one was met by: a triangle is in several cells.
    let mut seen = vec![usize::MAX; natural.len()];
    for (k, d) in graded.iter().filter_map(ccw).enumerate() {
        let (lo, hi) = grid.span(&d);
        for cell in (lo[1]..=hi[1]).flat_map(|cy| (lo[0]..=hi[0]).map(move |cx| [cx, cy])) {
            for &i in grid.at(cell) {
                if seen[i] == k {
                    continue;
                }
                seen[i] = k;
                let g = &natural[i];
                let piece: Vec<Corner> = inside(&plan(&d), plan(g))
                    .into_iter()
                    .map(|p| (p, plane_z(&d, p) - plane_z(g, p)))
                    .collect();
                if !piece.is_empty() {
                    visit(&piece);
                }
            }
        }
    }
}

/// A uniform grid over the natural triangles' boxes, so a graded triangle meets only those near it.
struct Grid {
    from: P,
    size: f64,
    n: [usize; 2],
    cells: Vec<Vec<usize>>,
}

impl Grid {
    fn new(tris: &[Triangle]) -> Self {
        let (mut lo, mut hi) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in tris.iter().flatten() {
            lo = [minimum(lo[0], p[0]), minimum(lo[1], p[1])];
            hi = [maximum(hi[0], p[0]), maximum(hi[1], p[1])];
        }
        let wide = [hi[0] - lo[0], hi[1] - lo[1]];
        let side = (tris.len() as f64).sqrt().ceil().clamp(1.0, 2048.0);
        let size = maximum(maximum(wide[0], wide[1]) / side, 1e-9);
        let n = wide.map(|w| ((w / size).ceil() as usize).max(1));
        let mut grid = Self {
            from: lo,
            size,
            n,
            cells: vec![Vec::new(); n[0] * n[1]],
        };
        for (i, t) in tris.iter().enumerate() {
            let (a, b) = grid.span(t);
            for cy in a[1]..=b[1] {
                for cx in a[0]..=b[0] {
                    grid.cells[cy * n[0] + cx].push(i);
                }
            }
        }
        grid
    }

    fn at(&self, cell: [usize; 2]) -> &[usize] {
        &self.cells[cell[1] * self.n[0] + cell[0]]
    }

    /// The cells the triangle's box covers, the first and the last.
    fn span(&self, t: &Triangle) -> ([usize; 2], [usize; 2]) {
        let cell = |v: f64, k: usize| {
            ((v - self.from[k]) / self.size)
                .floor()
                .clamp(0.0, (self.n[k] - 1) as f64) as usize
        };
        let least = |k: usize| minimum_of(t.iter().map(|p| p[k]));
        let most = |k: usize| maximum_of(t.iter().map(|p| p[k]));
        (
            [cell(least(0), 0), cell(least(1), 1)],
            [cell(most(0), 0), cell(most(1), 1)],
        )
    }
}
