//! A general NURBS curve (docs/adr/0259): evaluated with de Boor's algorithm
//! in homogeneous coordinates, its derivatives from the basis functions'
//! (Piegl and Tiller, The NURBS Book, A2.3 and A4.2), split exactly by knot
//! insertion (A5.1), measured by adaptive Gauss–Legendre quadrature of its
//! speed and searched for the nearest point by Newton's method from a sampled
//! start. The source numbers are never rounded: a split curve is the same
//! curve, its control points the inserted ones. Drawing, picking and the
//! area of a closed curve use `tessellate`'s points, every chord within the
//! tolerance; measures, snaps and cuts use the curve itself.

use crate::coords::{Coords, Z};
use crate::geom::curve_outline::{Spot, to_line};
use crate::geom::quadrature::integrate;
use crate::vec2::Vec2;
use kentos_num::{maximum, minimum};

const fn v(x: f64, y: f64) -> Vec2 {
    Vec2::new(x, y)
}

/// The drawing's tolerance for a curve as points, metres (as `curve_outline`'s).
pub const TOLERANCE: f64 = 1e-4;
/// How deep a span is halved at most when tessellated.
const DEPTH: u32 = 18;

/// A NURBS curve's numbers.
#[derive(Clone, Debug, PartialEq)]
pub struct Nurbs<'a> {
    pub degree: usize,
    pub ctrl: &'a [Vec2],
    pub knots: &'a [f64],
    pub weights: Option<&'a [f64]>,
}

/// A curve owned: what a split gives.
#[derive(Clone, Debug, PartialEq)]
pub struct OwnedNurbs {
    pub degree: usize,
    pub ctrl: Vec<Vec2>,
    pub knots: Vec<f64>,
    pub weights: Option<Vec<f64>>,
}

/// A curve and its control points' Zs, one per control point, none where one has none (docs/adr/9407 decision 23):
/// what [`Nurbs::insert`], [`Nurbs::split`] and [`Nurbs::sub`] give, the same curve in space.
#[derive(Clone, Debug, PartialEq)]
pub struct WithZs {
    pub curve: OwnedNurbs,
    pub zs: Vec<Option<f64>>,
}

impl OwnedNurbs {
    pub fn view(&self) -> Nurbs<'_> {
        Nurbs {
            degree: self.degree,
            ctrl: &self.ctrl,
            knots: &self.knots,
            weights: self.weights.as_deref(),
        }
    }
}

impl<'a> Nurbs<'a> {
    /// Whether the numbers make a curve (the contract's rule, `nurbs_problem`, in short).
    pub fn valid(&self) -> bool {
        let (p, n) = (self.degree, self.ctrl.len());
        p >= 1
            && n > p
            && self.knots.len() == n + p + 1
            && self.knots.windows(2).all(|w| w[1] >= w[0])
            && self.knots.iter().all(|k| k.is_finite())
            && self.knots[n] > self.knots[p]
            && self
                .weights
                .is_none_or(|w| w.len() == n && w.iter().all(|x| *x > 0.0 && x.is_finite()))
    }

    /// The parameter interval the curve runs over.
    pub fn domain(&self) -> (f64, f64) {
        (self.knots[self.degree], self.knots[self.ctrl.len()])
    }

    fn w(&self, i: usize) -> f64 {
        self.weights.map_or(1.0, |w| w[i])
    }

    /// The knot span holding `u` (A2.1): knots[i] ≤ u < knots[i + 1], the last span for the domain's end.
    fn span(&self, u: f64) -> usize {
        let (p, n) = (self.degree, self.ctrl.len() - 1);
        let k = self.knots;
        if u >= k[n + 1] {
            let mut i = n;
            while i > p && k[i] >= k[n + 1] {
                i -= 1;
            }
            return i;
        }
        if u <= k[p] {
            let mut i = p;
            while i < n && k[i + 1] <= k[p] {
                i += 1;
            }
            return i;
        }
        let (mut lo, mut hi) = (p, n + 1);
        while hi - lo > 1 {
            let mid = (lo + hi) / 2;
            if u < k[mid] {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        lo
    }

    /// The basis functions and their derivatives to `nd` at `u` in span `i` (A2.3): `ders[k][j]`.
    fn basis_ders(&self, i: usize, u: f64, nd: usize) -> Vec<Vec<f64>> {
        let p = self.degree;
        let k = self.knots;
        let mut ndu = vec![vec![0.0; p + 1]; p + 1];
        let mut left = vec![0.0; p + 1];
        let mut right = vec![0.0; p + 1];
        ndu[0][0] = 1.0;
        for j in 1..=p {
            left[j] = u - k[i + 1 - j];
            right[j] = k[i + j] - u;
            let mut saved = 0.0;
            for r in 0..j {
                ndu[j][r] = right[r + 1] + left[j - r];
                let temp = if ndu[j][r] == 0.0 {
                    0.0
                } else {
                    ndu[r][j - 1] / ndu[j][r]
                };
                ndu[r][j] = saved + right[r + 1] * temp;
                saved = left[j - r] * temp;
            }
            ndu[j][j] = saved;
        }
        let nd = nd.min(p);
        let mut ders = vec![vec![0.0; p + 1]; nd + 1];
        for j in 0..=p {
            ders[0][j] = ndu[j][p];
        }
        let mut a = [vec![0.0; p + 1], vec![0.0; p + 1]];
        for r in 0..=p {
            let (mut s1, mut s2) = (0usize, 1usize);
            a[0][0] = 1.0;
            for kk in 1..=nd {
                let mut d = 0.0;
                let rk = r as isize - kk as isize;
                let pk = p as isize - kk as isize;
                if r >= kk {
                    let den = ndu[(pk + 1) as usize][rk as usize];
                    a[s2][0] = if den == 0.0 { 0.0 } else { a[s1][0] / den };
                    d = a[s2][0] * ndu[rk as usize][pk as usize];
                }
                let j1 = if rk >= -1 { 1 } else { (-rk) as usize };
                let j2 = if (r as isize - 1) <= pk {
                    kk - 1
                } else {
                    p - r
                };
                for j in j1..=j2 {
                    let den = ndu[(pk + 1) as usize][(rk + j as isize) as usize];
                    a[s2][j] = if den == 0.0 {
                        0.0
                    } else {
                        (a[s1][j] - a[s1][j - 1]) / den
                    };
                    d += a[s2][j] * ndu[(rk + j as isize) as usize][pk as usize];
                }
                if r as isize <= pk {
                    let den = ndu[(pk + 1) as usize][r];
                    a[s2][kk] = if den == 0.0 {
                        0.0
                    } else {
                        -a[s1][kk - 1] / den
                    };
                    d += a[s2][kk] * ndu[r][pk as usize];
                }
                ders[kk][r] = d;
                std::mem::swap(&mut s1, &mut s2);
            }
        }
        let mut f = p as f64;
        for kk in 1..=nd {
            for j in 0..=p {
                ders[kk][j] *= f;
            }
            f *= (p - kk) as f64;
        }
        ders
    }

    /// The point and its derivatives to `nd` (2 at most) at `u` (A4.2 for the rational curve).
    pub fn derivs(&self, u: f64, nd: usize) -> Vec<Vec2> {
        let (lo, hi) = self.domain();
        let u = u.clamp(lo, hi);
        let p = self.degree;
        let i = self.span(u);
        let nd = nd.min(2);
        let n = self.basis_ders(i, u, nd);
        // Relative to the span's first control point: a rational curve moves with its control points,
        // and far from the origin (map coordinates) the derivatives keep their digits.
        let o = self.ctrl[i - p];
        // Aders (weighted point) and wders.
        let mut aders = vec![v(0.0, 0.0); nd + 1];
        let mut wders = vec![0.0; nd + 1];
        for k in 0..=nd {
            if k > p {
                break;
            }
            for j in 0..=p {
                let c = i - p + j;
                let w = self.w(c);
                aders[k].x += n[k][j] * (self.ctrl[c].x - o.x) * w;
                aders[k].y += n[k][j] * (self.ctrl[c].y - o.y) * w;
                wders[k] += n[k][j] * w;
            }
        }
        let binom = |a: usize, b: usize| -> f64 {
            let mut r = 1.0;
            for t in 0..b {
                r = r * (a - t) as f64 / (t + 1) as f64;
            }
            r
        };
        let mut ck = vec![v(0.0, 0.0); nd + 1];
        for k in 0..=nd {
            let mut x = aders[k].x;
            let mut y = aders[k].y;
            for j in 1..=k {
                let b = binom(k, j) * wders[j];
                x -= b * ck[k - j].x;
                y -= b * ck[k - j].y;
            }
            ck[k] = v(x / wders[0], y / wders[0]);
        }
        ck[0] = v(ck[0].x + o.x, ck[0].y + o.y);
        ck
    }

    /// De Boor's steps at `u` (A4.1, in homogeneous coordinates) on the `N` numbers `at(i, first)` gives control point
    /// `i` of the span whose first is `first`: the weighted values, relative to the first's (as `derivs`), its weight
    /// last. Each number takes its own steps, so a curve's plan comes out the same whatever else is carried beside it.
    fn de_boor<const N: usize>(
        &self,
        u: f64,
        at: impl Fn(usize, usize) -> [f64; N],
    ) -> (usize, [f64; N]) {
        let (lo, hi) = self.domain();
        let u = u.clamp(lo, hi);
        let p = self.degree;
        let k = self.span(u);
        let first = k - p;
        let mut d: Vec<[f64; N]> = (0..=p).map(|j| at(first + j, first)).collect();
        for r in 1..=p {
            for j in (r..=p).rev() {
                let i = first + j;
                let den = self.knots[i + p + 1 - r] - self.knots[i];
                let a = if den == 0.0 {
                    0.0
                } else {
                    (u - self.knots[i]) / den
                };
                let prev = d[j - 1];
                for (c, x) in d[j].iter_mut().enumerate() {
                    *x = (1.0 - a) * prev[c] + a * *x;
                }
            }
        }
        (first, d[p])
    }

    /// The point at `u` (de Boor in homogeneous coordinates).
    pub fn point(&self, u: f64) -> Vec2 {
        let (first, [x, y, w]) = self.de_boor(u, |i, first| {
            let (c, o, w) = (self.ctrl[i], self.ctrl[first], self.w(i));
            [(c.x - o.x) * w, (c.y - o.y) * w, w]
        });
        let o = self.ctrl[first];
        v(x / w + o.x, y / w + o.y)
    }

    /// The point at `u` ([`Self::point`]'s, bit for bit) and the curve's Z there, from the control points' Zs `zs`
    /// (docs/adr/9407 decision 21): weighted as their places are, so the curve in space is the one whose plan is
    /// [`Self::point`]'s. None where a control point that weighs there has no Z (§6: no Z is made up): inside a span
    /// every one it is built from, at a clamped end only the end's own. The Zs are carried from the curve's first
    /// ([`z_base`], decision 24): a curve at one Z is at it everywhere, bit for bit.
    pub fn point_z(&self, u: f64, zs: &[Option<f64>]) -> (Vec2, Option<f64>) {
        let base = z_base(zs);
        let (first, [x, y, zw, gone, w]) = self.de_boor(u, |i, first| {
            let (c, o, w) = (self.ctrl[i], self.ctrl[first], self.w(i));
            // A point without a Z: its weight counted apart, nothing in the Z. De Boor's steps mix the points by
            // shares in [0, 1], so what is counted apart stays 0 exactly where no such point weighs.
            let (z, gone) = match zs.get(i).copied().flatten() {
                Some(z) => ((z - base) * w, 0.0),
                None => (0.0, w),
            };
            [(c.x - o.x) * w, (c.y - o.y) * w, z, gone, w]
        });
        let o = self.ctrl[first];
        (
            v(x / w + o.x, y / w + o.y),
            (gone == 0.0).then(|| zw / w + base),
        )
    }

    /// The distinct knots inside the domain, both ends included: the spans the curve is smooth on.
    pub fn breaks(&self) -> Vec<f64> {
        let (p, n) = (self.degree, self.ctrl.len());
        let mut b: Vec<f64> = self.knots[p..=n].to_vec();
        b.dedup();
        b
    }

    /// The curve as points, every chord within `tol` of it (its ends exact).
    pub fn tessellate(&self, tol: f64) -> Vec<Vec2> {
        self.tessellate_bounded(tol, usize::MAX).unwrap_or_default()
    }

    /// The same tolerance rule with a hard point budget. None means invalid input or a budget
    /// exhausted; no partial curve is returned (paper CAD output, ADR 0593).
    pub fn tessellate_bounded(&self, tol: f64, limit: usize) -> Option<Vec<Vec2>> {
        self.tessellate_with(&|u| self.point(u), tol, limit)
    }

    /// [`Self::tessellate`] with the curve's Z at each point from the control points' Zs `zs` ([`Self::point_z`]):
    /// a piece whose points all have a Z is halved until its chord is within `tol` of the curve in space, one without
    /// as its plan is (docs/adr/9407 decision 21).
    pub fn tessellate_z(&self, zs: &[Option<f64>], tol: f64) -> Vec<(Vec2, Option<f64>)> {
        self.tessellate_with(&|u| self.point_z(u, zs), tol, usize::MAX)
            .unwrap_or_default()
    }

    /// The tessellation of the points `at` gives, a point in plan or with its Z ([`Spot`]).
    fn tessellate_with<T: Spot, F: Fn(f64) -> T>(
        &self,
        at: &F,
        tol: f64,
        limit: usize,
    ) -> Option<Vec<T>> {
        if !self.valid() || !tol.is_finite() || tol <= 0. || limit < 2 {
            return None;
        }
        let breaks = self.breaks();
        let mut out = vec![at(*breaks.first()?)];
        for w in breaks.windows(2) {
            let (u0, u1) = (w[0], w[1]);
            let p0 = *out.last()?;
            let p1 = at(u1);
            let min = if self.degree >= 2 { 2 } else { 0 };
            if !self.refine(at, tol, (u0, p0), (u1, p1), 0, min, limit, &mut out) {
                return None;
            }
        }
        Some(out)
    }

    /// The curve as points ([`Self::tessellate`]'s form): within `tol` of it in and near `b`, within [`TOLERANCE`] away
    /// from it, and never coarser than [`Self::tessellate`] at [`TOLERANCE`] (docs/adr/9233). A piece is near `b` when
    /// the box of its five probes, grown by how far they stray from its chord, meets it. The deep view's curve
    /// (plan/render.md RM-09): a NURBS kept its 0.1 mm chords at every zoom, a hundred pixels at 10⁶ px/m.
    pub fn tessellate_in_box(&self, b: &crate::geometry::Bounds, tol: f64) -> Vec<Vec2> {
        if !self.valid() || !(tol > 0.0) {
            return Vec::new();
        }
        let near_tol = minimum(tol, TOLERANCE);
        let breaks = self.breaks();
        let Some(&first) = breaks.first() else {
            return Vec::new();
        };
        let mut out = vec![self.point(first)];
        let min = if self.degree >= 2 { 2 } else { 0 };
        for w in breaks.windows(2) {
            let p0 = out[out.len() - 1];
            let p1 = self.point(w[1]);
            self.refine_in_box(b, near_tol, [w[0], w[1]], [p0, p1], 0, min, &mut out);
        }
        out
    }

    /// [`Self::refine`]'s halving, its tolerance `near_tol` where the piece is near `b`, [`TOLERANCE`] elsewhere.
    #[allow(clippy::too_many_arguments)]
    fn refine_in_box(
        &self,
        b: &crate::geometry::Bounds,
        near_tol: f64,
        [u0, u1]: [f64; 2],
        [p0, p1]: [Vec2; 2],
        depth: u32,
        min: u32,
        out: &mut Vec<Vec2>,
    ) {
        let um = 0.5 * (u0 + u1);
        let pm = self.point(um);
        let q1 = self.point(0.5 * (u0 + um));
        let q3 = self.point(0.5 * (um + u1));
        let far = maximum(
            maximum(to_line(pm, p0, p1), to_line(q1, p0, p1)),
            to_line(q3, p0, p1),
        );
        let (mut lo, mut hi) = (p0, p0);
        for p in [p1, pm, q1, q3] {
            lo = Vec2::new(minimum(lo.x, p.x), minimum(lo.y, p.y));
            hi = Vec2::new(maximum(hi.x, p.x), maximum(hi.y, p.y));
        }
        let near = !(hi.x + far < b.min_x
            || lo.x - far > b.max_x
            || hi.y + far < b.min_y
            || lo.y - far > b.max_y);
        let tol = if near { near_tol } else { TOLERANCE };
        if depth < DEPTH && (depth < min || far > tol) {
            self.refine_in_box(b, near_tol, [u0, um], [p0, pm], depth + 1, min, out);
            self.refine_in_box(b, near_tol, [um, u1], [pm, p1], depth + 1, min, out);
        } else {
            out.push(p1);
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn refine<T: Spot, F: Fn(f64) -> T>(
        &self,
        at: &F,
        tol: f64,
        (u0, p0): (f64, T),
        (u1, p1): (f64, T),
        depth: u32,
        min: u32,
        limit: usize,
        out: &mut Vec<T>,
    ) -> bool {
        if out.len() >= limit {
            return false;
        }
        let um = 0.5 * (u0 + u1);
        let pm = at(um);
        let q1 = at(0.5 * (u0 + um));
        let q3 = at(0.5 * (um + u1));
        let far = maximum(
            maximum(pm.off_line(p0, p1), q1.off_line(p0, p1)),
            q3.off_line(p0, p1),
        );
        if depth >= DEPTH && far > tol && limit != usize::MAX {
            return false;
        }
        if depth < DEPTH && (depth < min || far > tol) {
            self.refine(at, tol, (u0, p0), (um, pm), depth + 1, min, limit, out)
                && self.refine(at, tol, (um, pm), (u1, p1), depth + 1, min, limit, out)
        } else {
            out.push(p1);
            true
        }
    }

    /// The length of the curve between `a` and `b` (parameters), span by span.
    pub fn length_between(&self, a: f64, b: f64) -> f64 {
        let (a, b) = if a <= b { (a, b) } else { (b, a) };
        let speed = |u: f64| {
            let d = self.derivs(u, 1)[1];
            kentos_num::hypot(d.x, d.y)
        };
        let mut total = 0.0;
        for w in self.breaks().windows(2) {
            let (s, e) = (maximum(w[0], a), minimum(w[1], b));
            if e > s {
                total += integrate(&speed, s, e, 1e-14);
            }
        }
        total
    }

    /// The whole curve's length.
    pub fn length(&self) -> f64 {
        let (lo, hi) = self.domain();
        self.length_between(lo, hi)
    }

    /// The area the curve and the chord from its end back to its start enclose, signed (positive
    /// counter-clockwise): Green's ½∮(x dy − y dx), span by span; for a closed curve its area.
    pub fn signed_area(&self) -> f64 {
        let f = |u: f64| {
            let d = self.derivs(u, 1);
            0.5 * (d[0].x * d[1].y - d[0].y * d[1].x)
        };
        let mut total = 0.0;
        for w in self.breaks().windows(2) {
            total += integrate(&f, w[0], w[1], 1e-14);
        }
        let (lo, hi) = self.domain();
        let (a, b) = (self.point(hi), self.point(lo));
        total + 0.5 * (a.x * b.y - a.y * b.x)
    }

    /// The parameter at arc length `s` from the start (Newton on the length, kept in its bracket).
    pub fn param_at_length(&self, s: f64) -> f64 {
        let (lo, hi) = self.domain();
        let total = self.length();
        if s <= 0.0 {
            return lo;
        }
        if s >= total {
            return hi;
        }
        let (mut a, mut b) = (lo, hi);
        let mut u = lo + (hi - lo) * s / total;
        for _ in 0..60 {
            let f = self.length_between(lo, u) - s;
            if f.abs() <= 1e-12 * maximum(total, 1.0) {
                break;
            }
            if f > 0.0 {
                b = u;
            } else {
                a = u;
            }
            let d = self.derivs(u, 1)[1];
            let speed = kentos_num::hypot(d.x, d.y);
            let next = if speed > 0.0 { u - f / speed } else { f64::NAN };
            u = if next.is_finite() && next > a && next < b {
                next
            } else {
                0.5 * (a + b)
            };
        }
        u
    }

    /// The parameter of the point nearest `q` (a sampled start refined by Newton's method).
    pub fn closest(&self, q: Vec2) -> f64 {
        let (lo, hi) = self.domain();
        let breaks = self.breaks();
        let per = 8 * self.degree.max(1);
        let (mut best_u, mut best_d) = (lo, f64::INFINITY);
        for w in breaks.windows(2) {
            for s in 0..=per {
                let u = w[0] + (w[1] - w[0]) * s as f64 / per as f64;
                let p = self.point(u);
                let d = sq(p.x - q.x) + sq(p.y - q.y);
                if d < best_d {
                    best_d = d;
                    best_u = u;
                }
            }
        }
        let mut u = best_u;
        for _ in 0..30 {
            let d = self.derivs(u, 2);
            let r = v(d[0].x - q.x, d[0].y - q.y);
            let f = d[1].x * r.x + d[1].y * r.y;
            let df = d[2].x * r.x + d[2].y * r.y + d[1].x * d[1].x + d[1].y * d[1].y;
            if df == 0.0 {
                break;
            }
            let next = (u - f / df).clamp(lo, hi);
            if (next - u).abs() <= 1e-15 * maximum(hi - lo, 1.0) {
                u = next;
                break;
            }
            u = next;
        }
        // Newton may wander to a worse local minimum: keep the better of it and the sample.
        let dist = |u: f64| {
            let p = self.point(u);
            sq(p.x - q.x) + sq(p.y - q.y)
        };
        if dist(u) <= dist(best_u) { u } else { best_u }
    }

    /// The curve's Z at `q` when `q` lies on it in plan, within the touch tolerance, from the control points' Zs `zs`
    /// ([`Self::point_z`]); none off it, or where the curve has none there. A point put on the curve takes its Z there,
    /// as a vertex put on an edge takes the edge's; one put off it gets none, which would be made up (docs/adr/9407
    /// decisions 8 and 25).
    pub fn z_put_on(&self, zs: &[Option<f64>], q: Vec2) -> Option<f64> {
        let (on, z) = self.point_z(self.closest(q), zs);
        let d = kentos_num::hypot(on.x - q.x, on.y - q.y);
        if d <= kentos_num::tol::TOUCH.metres() {
            z
        } else {
            None
        }
    }

    /// Bounds of the curve: of its tessellation, which the convex hull of its control points contains.
    pub fn bounds(&self) -> [f64; 4] {
        let mut b = [
            f64::INFINITY,
            f64::INFINITY,
            f64::NEG_INFINITY,
            f64::NEG_INFINITY,
        ];
        for p in self.tessellate(TOLERANCE) {
            b[0] = minimum(b[0], p.x);
            b[1] = minimum(b[1], p.y);
            b[2] = maximum(b[2], p.x);
            b[3] = maximum(b[3], p.y);
        }
        b
    }

    /// The curve with `u` inserted `r` times (A5.1, in homogeneous coordinates), its control points' Zs `zs` carried
    /// (docs/adr/9407 decision 23): a new control point's Z is made as its place is, from the weighted Zs of the points
    /// it is made from, so the curve in space is the same ([`Self::point_z`]'s). A new point made from one without a Z
    /// has none (§6: no Z is made up). Empty `zs`: a curve in plan, its points without one. The Zs are carried from
    /// the curve's first ([`z_base`]), and the points the insertion leaves keep their places and Zs as given (decision
    /// 24): a number weighted and unweighted again can lose its last bit.
    pub fn insert(&self, zs: &[Option<f64>], u: f64, r: usize) -> WithZs {
        let p = self.degree;
        let np = self.ctrl.len() - 1;
        let s = self.knots.iter().filter(|x| **x == u).count();
        // At an unclamped right domain end, insertion uses the knot on
        // the right (A5.1), not the left span used for endpoint evaluation.
        // Otherwise the last inserted control repeats and loses the endpoint.
        let k = if u == self.domain().1 && s < p {
            self.knots
                .iter()
                .rposition(|k| *k == u)
                .unwrap_or_else(|| self.span(u))
        } else {
            self.span(u)
        };
        let r = r.min(p.saturating_sub(s));
        if r == 0 {
            return self.with_zs(zs);
        }
        // Each point's place and Z weighted, its weight, and the weight of a point without a Z counted apart (as in
        // `point_z`): the steps mix points by shares in [0, 1], so what is counted apart stays 0 exactly where no
        // such point is mixed in.
        let base = z_base(zs);
        let pw: Vec<[f64; 5]> = (0..=np)
            .map(|i| {
                let w = self.w(i);
                let (z, gone) = match zs.get(i).copied().flatten() {
                    Some(z) => ((z - base) * w, 0.0),
                    None => (0.0, w),
                };
                [self.ctrl[i].x * w, self.ctrl[i].y * w, w, z, gone]
            })
            .collect();
        let mp = np + p + 1;
        let mut uq = Vec::with_capacity(mp + r + 1);
        uq.extend_from_slice(&self.knots[..=k]);
        uq.extend(std::iter::repeat_n(u, r));
        uq.extend_from_slice(&self.knots[k + 1..]);
        let mut qw = vec![[0.0; 5]; np + r + 1];
        qw[..=(k - p)].copy_from_slice(&pw[..=(k - p)]);
        qw[k - s + r..=np + r].copy_from_slice(&pw[k - s..=np]);
        let mut rw: Vec<[f64; 5]> = (0..=(p - s)).map(|i| pw[k - p + i]).collect();
        let mut l = 0;
        for j in 1..=r {
            l = k - p + j;
            for i in 0..=(p - j - s) {
                let alpha = (u - self.knots[l + i]) / (self.knots[i + k + 1] - self.knots[l + i]);
                let (next, here) = (rw[i + 1], rw[i]);
                rw[i] = std::array::from_fn(|c| alpha * next[c] + (1.0 - alpha) * here[c]);
            }
            qw[l] = rw[0];
            qw[k + r - j - s] = rw[p - j - s];
        }
        if l + 1 < k - s {
            qw[l + 1..k - s].copy_from_slice(&rw[1..k - s - l]);
        }
        let mut out = from_homogeneous(p, uq, &qw, self.weights.is_some(), base);
        // The points before the change and after it, as they were (their weights are copied whole).
        let left = (0..=(k - p)).map(|i| (i, i));
        let right = (k - s..=np).map(|i| (i + r, i));
        for (to, from) in left.chain(right) {
            out.curve.ctrl[to] = self.ctrl[from];
            out.zs[to] = zs.get(from).copied().flatten();
        }
        out
    }

    /// The curve as it is, a Z for each control point from `zs` (none past its end).
    fn with_zs(&self, zs: &[Option<f64>]) -> WithZs {
        WithZs {
            curve: OwnedNurbs {
                degree: self.degree,
                ctrl: self.ctrl.to_vec(),
                knots: self.knots.to_vec(),
                weights: self.weights.map(<[f64]>::to_vec),
            },
            zs: (0..self.ctrl.len())
                .map(|i| zs.get(i).copied().flatten())
                .collect(),
        }
    }

    /// The curve cut at `u` inside the domain: the part before and the part after, each the same curve, its control
    /// points' Zs carried ([`Self::insert`]).
    pub fn split(&self, zs: &[Option<f64>], u: f64) -> Option<(WithZs, WithZs)> {
        let (lo, hi) = self.domain();
        if !(u > lo && u < hi) {
            return None;
        }
        let p = self.degree;
        let full = self.insert(zs, u, p);
        let knots = &full.curve.knots;
        let first = knots.iter().position(|x| *x == u)?;
        // u now appears p times from `first` (or more, where it already was a knot of multiplicity ≥ p).
        let mut left_knots = knots[..first + p].to_vec();
        left_knots.push(u);
        let left_n = left_knots.len() - p - 1;
        let mut right_knots = vec![u];
        right_knots.extend_from_slice(&knots[first..]);
        let right_n = right_knots.len() - p - 1;
        let total = full.curve.ctrl.len();
        let take = |range: std::ops::Range<usize>, knots: Vec<f64>| WithZs {
            curve: OwnedNurbs {
                degree: p,
                ctrl: full.curve.ctrl[range.clone()].to_vec(),
                knots,
                weights: full
                    .curve
                    .weights
                    .as_ref()
                    .map(|w| w[range.clone()].to_vec()),
            },
            zs: full.zs[range].to_vec(),
        };
        Some((
            take(0..left_n, left_knots),
            take(total - right_n..total, right_knots),
        ))
    }

    /// The part of the curve between parameters `a` < `b` in the domain, its control points' Zs carried.
    pub fn sub(&self, zs: &[Option<f64>], a: f64, b: f64) -> Option<WithZs> {
        let (lo, hi) = self.domain();
        let (a, b) = (maximum(a, lo), minimum(b, hi));
        if !(b > a) {
            return None;
        }
        let right = if a > lo {
            self.split(zs, a)?.1
        } else {
            self.with_zs(zs)
        };
        if b < hi {
            Some(right.curve.view().split(&right.zs, b)?.0)
        } else {
            Some(right)
        }
    }

    /// The same curve run backwards.
    pub fn reversed(&self) -> OwnedNurbs {
        let (lo, hi) = (self.knots[0], self.knots[self.knots.len() - 1]);
        let mut ctrl = self.ctrl.to_vec();
        ctrl.reverse();
        let mut knots: Vec<f64> = self.knots.iter().map(|k| lo + hi - k).collect();
        knots.reverse();
        let weights = self.weights.map(|w| {
            let mut w = w.to_vec();
            w.reverse();
            w
        });
        OwnedNurbs {
            degree: self.degree,
            ctrl,
            knots,
            weights,
        }
    }
}

/// The Z a curve's Zs are carried relative to (docs/adr/9407 decision 24): its first control point's that has one, 0
/// when none has. A curve at one Z then carries 0s, and its places, pieces and copies come out at that Z bit for bit;
/// any other Z is rounded no worse than carried whole.
pub fn z_base(zs: &[Option<f64>]) -> f64 {
    zs.iter().flatten().copied().next().unwrap_or(0.0)
}

/// The curve of [`Nurbs::insert`]'s homogeneous points, their Zs relative to `base`: a point's Z where none of its
/// weight came from a point without one.
fn from_homogeneous(
    p: usize,
    knots: Vec<f64>,
    qw: &[[f64; 5]],
    rational: bool,
    base: f64,
) -> WithZs {
    let ctrl = qw.iter().map(|q| v(q[0] / q[2], q[1] / q[2])).collect();
    let weights = rational.then(|| qw.iter().map(|q| q[2]).collect());
    WithZs {
        curve: OwnedNurbs {
            degree: p,
            ctrl,
            knots,
            weights,
        },
        zs: qw
            .iter()
            .map(|q| (q[4] == 0.0).then(|| q[3] / q[2] + base))
            .collect(),
    }
}

fn sq(x: f64) -> f64 {
    x * x
}

/// A NURBS shape's curve, when its numbers make one.
pub fn of(shape: &crate::entity::Shape) -> Option<Nurbs<'_>> {
    match shape {
        crate::entity::Shape::Nurbs {
            degree,
            ctrl,
            knots,
            weights,
            ..
        } => {
            let n = Nurbs {
                degree: *degree,
                ctrl,
                knots,
                weights: weights.as_deref(),
            };
            n.valid().then_some(n)
        }
        _ => None,
    }
}

/// A NURBS shape with another curve: its closed and periodic words kept, its fit points dropped (the
/// curve is no longer the one drawn through them). Its control points take the curve's Zs (docs/adr/9407 decision
/// 23): `like`'s curve in plan gives one in plan, one at a level one at that level, one with a Z per point the Zs of
/// `c`.
pub fn with_curve(like: &crate::entity::Shape, c: WithZs, closed: bool) -> crate::entity::Shape {
    let periodic = matches!(like, crate::entity::Shape::Nurbs { periodic: true, .. }) && closed;
    let level = match like {
        crate::entity::Shape::Nurbs { ctrl, .. } => ctrl.z(),
        _ => &Z::None,
    };
    let WithZs { curve, zs } = c;
    let ctrl = match level {
        Z::None => Coords::plane(curve.ctrl),
        Z::Level(z) => Coords::level_or_plane(curve.ctrl, Some(*z)),
        Z::Each(_) | Z::Gaps(_) => Coords::read_or_plane(curve.ctrl, Some(&zs)),
    };
    crate::entity::Shape::Nurbs {
        degree: curve.degree,
        ctrl,
        knots: curve.knots,
        weights: curve.weights,
        closed,
        periodic,
        fit: None,
        fit_tolerance: None,
        tangents: None,
    }
}

/// The curve as points for drawing and hit tests: `tessellate` at the drawing's tolerance, or the
/// control polygon when the numbers make no curve (shown, not hidden).
pub fn outline(shape: &crate::entity::Shape) -> Vec<Vec2> {
    match (of(shape), shape) {
        (Some(n), _) => n.tessellate(TOLERANCE),
        (None, crate::entity::Shape::Nurbs { ctrl, .. }) => ctrl.to_vec(),
        _ => Vec::new(),
    }
}

/// [`outline`] with the curve's Z at each point (docs/adr/9407 decision 21): an XY curve's [`outline`], a level one's
/// at its level; with a Z per control point, its chords within the tolerance of the curve in space
/// ([`Nurbs::tessellate_z`]), a point whose span is built from a control point without a Z without one. The control
/// polygon with its Zs when the numbers make no curve.
pub fn outline_z(shape: &crate::entity::Shape) -> Coords {
    let crate::entity::Shape::Nurbs { ctrl, .. } = shape else {
        return Coords::default();
    };
    match ctrl.z() {
        Z::None => return Coords::plane(outline(shape)),
        Z::Level(z) => return Coords::level_or_plane(outline(shape), Some(*z)),
        Z::Each(_) | Z::Gaps(_) => {}
    }
    let Some(n) = of(shape) else {
        return ctrl.clone();
    };
    let zs: Vec<Option<f64>> = ctrl.with_z().map(|(_, z)| z).collect();
    let points = n.tessellate_z(&zs, TOLERANCE);
    let mut out = Coords::begin(ctrl.z(), points.len());
    for (p, z) in points {
        out.push(p, z);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::{FRAC_1_SQRT_2, PI};

    fn quarter() -> (Vec<Vec2>, Vec<f64>, Vec<f64>) {
        (
            vec![v(1.0, 0.0), v(1.0, 1.0), v(0.0, 1.0)],
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            vec![1.0, FRAC_1_SQRT_2, 1.0],
        )
    }

    /// The deep view's NURBS (docs/adr/9233): a rational quarter circle in and near a box round to its tolerance,
    /// every point on the circle, coarse away from it; over everything at the drawing's tolerance, its own points.
    #[test]
    fn a_curve_in_a_box_is_round_to_the_box_s_tolerance() {
        let (c, k, w) = quarter();
        let n = Nurbs {
            degree: 2,
            ctrl: &c,
            knots: &k,
            weights: Some(&w),
        };
        let h = std::f64::consts::FRAC_1_SQRT_2;
        let b = crate::geometry::Bounds {
            min_x: h - 1e-3,
            min_y: h - 1e-3,
            max_x: h + 1e-3,
            max_y: h + 1e-3,
        };
        let pts = n.tessellate_in_box(&b, 1e-9);
        for p in &pts {
            assert!(
                ((p.x * p.x + p.y * p.y).sqrt() - 1.0).abs() < 1e-14,
                "{p:?}"
            );
        }
        // A chord in the box strays from the circle by at most the tolerance: its sagitta 1 − cos(half its angle).
        let mut inside = 0;
        for s in pts.windows(2) {
            let m = Vec2::new(0.5 * (s[0].x + s[1].x), 0.5 * (s[0].y + s[1].y));
            if m.x >= b.min_x && m.x <= b.max_x && m.y >= b.min_y && m.y <= b.max_y {
                inside += 1;
                assert!(
                    1.0 - (m.x * m.x + m.y * m.y).sqrt() <= 1e-9 + 1e-15,
                    "{s:?}"
                );
            }
        }
        assert!(
            inside > 0 && pts.len() < 200,
            "{inside} chords in the box, {} points",
            pts.len()
        );
        // Coarser than the drawing nowhere: over everything at its tolerance, the same points.
        let all = crate::geometry::Bounds {
            min_x: -1e9,
            min_y: -1e9,
            max_x: 1e9,
            max_y: 1e9,
        };
        assert_eq!(
            n.tessellate_in_box(&all, TOLERANCE),
            n.tessellate(TOLERANCE)
        );
        assert_eq!(n.tessellate_in_box(&all, 0.01), n.tessellate(TOLERANCE));
    }

    #[test]
    fn a_rational_quarter_circle_is_a_circle() {
        let (c, k, w) = quarter();
        let n = Nurbs {
            degree: 2,
            ctrl: &c,
            knots: &k,
            weights: Some(&w),
        };
        assert!(n.valid());
        for i in 0..=10 {
            let p = n.point(i as f64 / 10.0);
            assert!(((p.x * p.x + p.y * p.y).sqrt() - 1.0).abs() < 1e-15);
        }
        assert!((n.length() - PI / 2.0).abs() < 1e-14, "{}", n.length());
        // The tangent at the start is vertical, the curvature's sign towards the centre.
        let d = n.derivs(0.0, 2);
        assert!(d[1].x.abs() < 1e-15 && d[1].y > 0.0);
        let mid = n.point(n.param_at_length(PI / 4.0));
        assert!(
            (mid.x - FRAC_1_SQRT_2).abs() < 1e-12 && (mid.y - FRAC_1_SQRT_2).abs() < 1e-12,
            "{mid:?}"
        );
        let u = n.closest(v(2.0, 2.0));
        let q = n.point(u);
        assert!(
            (q.x - FRAC_1_SQRT_2).abs() < 1e-12 && (q.y - FRAC_1_SQRT_2).abs() < 1e-12,
            "{q:?}"
        );
    }

    #[test]
    fn a_split_keeps_the_curve() {
        let c = vec![
            v(0.0, 0.0),
            v(1.0, 3.0),
            v(3.0, 3.0),
            v(4.0, 0.0),
            v(6.0, -2.0),
        ];
        let k = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
        let w = [1.0, 2.0, 0.5, 1.0, 1.5];
        for weights in [None, Some(&w[..])] {
            let n = Nurbs {
                degree: 3,
                ctrl: &c,
                knots: &k,
                weights,
            };
            for cut in [0.2, 0.5, 0.77] {
                let (a, b) = n.split(&[], cut).expect("a split");
                let (a, b) = (a.curve, b.curve);
                assert!(a.view().valid() && b.view().valid(), "{a:?} {b:?}");
                for i in 0..=20 {
                    let t = i as f64 / 20.0;
                    let ua = cut * t;
                    let pa = a.view().point(ua);
                    let pn = n.point(ua);
                    assert!((pa.x - pn.x).abs() < 1e-12 && (pa.y - pn.y).abs() < 1e-12);
                    let ub = cut + (1.0 - cut) * t;
                    let pb = b.view().point(ub);
                    let pn = n.point(ub);
                    assert!((pb.x - pn.x).abs() < 1e-12 && (pb.y - pn.y).abs() < 1e-12);
                }
                let total = a.view().length() + b.view().length();
                assert!((total - n.length()).abs() < 1e-11);
            }
            let r = n.reversed();
            let (lo, hi) = r.view().domain();
            let p = r.view().point(lo);
            assert_eq!((p.x, p.y), (6.0, -2.0));
            assert!((r.view().length() - n.length()).abs() < 1e-12);
            assert_eq!(r.view().point(hi), v(0.0, 0.0));
        }
    }

    #[test]
    fn tessellation_stays_within_the_tolerance() {
        let (c, k, w) = quarter();
        let n = Nurbs {
            degree: 2,
            ctrl: &c,
            knots: &k,
            weights: Some(&w),
        };
        let pts = n.tessellate(1e-5);
        for pair in pts.windows(2) {
            let m = v((pair[0].x + pair[1].x) / 2.0, (pair[0].y + pair[1].y) / 2.0);
            assert!(1.0 - (m.x * m.x + m.y * m.y).sqrt() <= 1e-5);
        }
        assert_eq!(pts[0], v(1.0, 0.0));
        assert_eq!(*pts.last().unwrap(), v(0.0, 1.0));
    }
}

#[cfg(test)]
mod bounded_tests {
    use super::*;
    #[test]
    fn bounded_tessellation_is_complete_or_fails_without_a_partial_curve() {
        let ctrl = [Vec2::new(1., 0.), Vec2::new(1., 1.), Vec2::new(0., 1.)];
        let knots = [0., 0., 0., 1., 1., 1.];
        let weights = [1., core::f64::consts::FRAC_1_SQRT_2, 1.];
        let n = Nurbs {
            degree: 2,
            ctrl: &ctrl,
            knots: &knots,
            weights: Some(&weights),
        };
        assert!(n.tessellate_bounded(1e-8, 2).is_none());
        assert!(n.tessellate_bounded(0., 1000).is_none());
        let points = n.tessellate_bounded(1e-4, 1000).unwrap();
        assert_eq!(points.first(), Some(&ctrl[0]));
        assert_eq!(points.last(), Some(&ctrl[2]));
        for p in points {
            assert!((kentos_num::hypot(p.x, p.y) - 1.).abs() < 1e-12);
        }
    }
}
