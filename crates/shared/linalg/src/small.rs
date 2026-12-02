//! Small systems on the stack (docs/adr/9406 §2): N linear equations by Gaussian elimination with partial pivoting,
//! a Cholesky factor, its forward substitution and its inverse, a symmetric 2×2's eigenvalues and axis, and a symmetric N×N's
//! eigenvalues and eigenvectors by cyclic Jacobi rotations.
//!
//! Each is IEEE 754 arithmetic in the order written here, so its answer is the same double on every platform and an
//! independent reference (`fixtures/linalg/v1/small.json`) takes the same steps. The orders are those of the copies
//! this replaces (the projective fit's and the NCZ sheet's eliminations, a GNSS baseline's 3×3 covariance, the error
//! ellipses' 2×2, the point cloud registration's Jacobi), so their results do not change, but for the 2×2's eigenvalue
//! of the smaller size: it is the determinant over the other, without the copies' cancellation (docs/adr/9406 §5.1;
//! its exact values are `fixtures/linalg/v1/sym2.json`). When a pivot is too small is the caller's rule, named:
//! [`Pivot`], [`Definite`].

use kentos_num::{atan2, diff_of_products, hypot};

use crate::dense::{Definite, cholesky_into, forward_into, lower_inverse_into};

/// The largest size among `values`, or NaN when one is NaN: `kentos_num::maximum` folded over their sizes from zero,
/// in one pass without its branches. A size is never −0, so `maximum`'s rule for equal zeros never applies.
pub(crate) fn largest_size(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut m = 0.0f64;
    let mut nan = false;
    for v in values {
        let x = v.abs();
        nan |= x.is_nan();
        m = if x > m { x } else { m };
    }
    if nan { f64::NAN } else { m }
}

/// The index in `from..to` whose `size` is largest, the last of equal ones. A NaN counts as the largest: once met it
/// is kept, and every rule refuses it. The choice of `max_by` over `total_cmp`, with one comparison per row.
pub(crate) fn pivot_row(from: usize, to: usize, size: impl Fn(usize) -> f64) -> usize {
    let mut p = from;
    let mut best = size(from);
    for r in from + 1..to {
        let v = size(r);
        if v >= best || v.is_nan() {
            best = v;
            p = r;
        }
    }
    p
}

/// When a pivot is too small to divide by. A pivot is used only when its size is above the rule's threshold, so a
/// NaN pivot never is; the equations then have no single solution.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pivot {
    /// Above zero: only an exact zero is refused.
    Exact,
    /// Above this size.
    Absolute(f64),
    /// Above this share of the largest diagonal entry's size, read before elimination.
    RelativeToDiagonal(f64),
    /// Above this share of the largest entry's size, read before elimination.
    RelativeToLargest(f64),
}

impl Pivot {
    /// The size a pivot of `a` must be above; NaN, so that every pivot is refused, when an entry the rule reads is
    /// one.
    pub fn threshold<const N: usize>(self, a: &[[f64; N]; N]) -> f64 {
        self.threshold_of(a.as_flattened(), N)
    }

    /// The same for `a`, `n` × `n` row by row (its length checked by the caller).
    pub(crate) fn threshold_of(self, a: &[f64], n: usize) -> f64 {
        match self {
            Pivot::Exact => 0.0,
            Pivot::Absolute(least) => least,
            Pivot::RelativeToDiagonal(share) => share * largest_size((0..n).map(|i| a[i * n + i])),
            Pivot::RelativeToLargest(share) => share * largest_size(a.iter().copied()),
        }
    }
}

/// `x` with `a·x = b` by Gaussian elimination with partial pivoting; none when a pivot is not above `pivot`'s
/// threshold or the solution is not finite.
///
/// In each column the pivot is the entry largest by size at or below the diagonal, the last of equal ones (a NaN
/// counts as the largest and is refused). A row whose multiplier is zero is left as it is, as exact arithmetic leaves
/// it: subtracting zero times an infinity would make it NaN. The back substitution sums a row's products in column
/// order.
pub fn solve<const N: usize>(
    mut a: [[f64; N]; N],
    mut b: [f64; N],
    pivot: Pivot,
) -> Option<[f64; N]> {
    let least = pivot.threshold(&a);
    for col in 0..N {
        let p = pivot_row(col, N, |r| a[r][col].abs());
        if !(a[p][col].abs() > least) {
            return None;
        }
        a.swap(col, p);
        b.swap(col, p);
        let top = a[col];
        for r in col + 1..N {
            let f = a[r][col] / top[col];
            if f != 0.0 {
                for k in col..N {
                    a[r][k] -= f * top[k];
                }
                b[r] -= f * b[col];
            }
        }
    }
    let mut x = [0.0; N];
    for i in (0..N).rev() {
        let s: f64 = (i + 1..N).map(|k| a[i][k] * x[k]).sum();
        x[i] = (b[i] - s) / a[i][i];
    }
    x.iter().all(|v| v.is_finite()).then_some(x)
}

/// The lower Cholesky factor of the symmetric `a` (its lower triangle read), or the first column whose pivot `rule`
/// refuses: [`Cholesky`](crate::dense::Cholesky)'s steps on the stack.
pub fn cholesky<const N: usize>(a: [[f64; N]; N], rule: Definite) -> Result<[[f64; N]; N], usize> {
    let mut l = [[0.0; N]; N];
    cholesky_into(a.as_flattened(), N, l.as_flattened_mut(), rule)?;
    Ok(l)
}

/// L⁻¹·b for the lower triangular `l`: each row's products subtracted in order, then divided by its diagonal.
pub fn forward<const N: usize>(l: &[[f64; N]; N], mut b: [f64; N]) -> [f64; N] {
    forward_into(l.as_flattened(), N, &mut b);
    b
}

/// L⁻¹ of the lower triangular `l`: [`Cholesky::lower_inverse`](crate::dense::Cholesky::lower_inverse)'s steps on the
/// stack, the same bits as [`forward`] on the unit vectors.
pub fn lower_inverse<const N: usize>(l: &[[f64; N]; N]) -> [[f64; N]; N] {
    let mut w = [[0.0; N]; N];
    lower_inverse_into(l.as_flattened(), N, w.as_flattened_mut());
    w
}

/// A symmetric 2×2's eigenvalues and the direction of the larger one's eigenvector.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sym2Eigen {
    /// The larger eigenvalue.
    pub larger: f64,
    /// The smaller eigenvalue.
    pub smaller: f64,
    /// `½·atan2(2q, p − s)`, in [−π/2, π/2]: from the first axis towards the second.
    pub angle: f64,
}

/// The eigenvalues of `[[p, q], [q, s]]` and the angle of the larger one's eigenvector.
///
/// The eigenvalues are m ± r, m = (p + s)/2 and r = √(((p − s)/2)² + q²) ([`hypot`]). The one of the larger size,
/// m + r when m ≥ 0 and m − r when not, adds two numbers of one sign. The other is the determinant ps − q², correctly
/// rounded ([`diff_of_products`]), over the first: not m ∓ r, the difference of two near numbers that loses a flat
/// ellipse's small axis. The first is within 3 doubles of the exact eigenvalue's nearest, the second within 5
/// (docs/adr/9406 §5.1).
///
/// Where the determinant has lost its digits the second is m ∓ r too: past the largest double (entries past 2⁵¹¹),
/// or under the normal doubles beside a first eigenvalue under ½. A NaN or an infinity among the entries gives m ± r.
pub fn sym2_eigen(p: f64, q: f64, s: f64) -> Sym2Eigen {
    let mid = (p + s) / 2.0;
    let root = hypot((p - s) / 2.0, q);
    let (larger, smaller) = if mid >= 0.0 {
        let larger = mid + root;
        (
            larger,
            over_determinant(p, q, s, larger).unwrap_or(mid - root),
        )
    } else {
        let smaller = mid - root;
        (
            over_determinant(p, q, s, smaller).unwrap_or(mid + root),
            smaller,
        )
    };
    Sym2Eigen {
        larger,
        smaller,
        angle: 0.5 * atan2(2.0 * q, p - s),
    }
}

/// The eigenvalue that is not `first`: the determinant over it, when the determinant holds its digits. It does when
/// it is a normal double, or finite beside a `first` of at least ½: then a subnormal's error, 2⁻¹⁰⁷⁵ at most, stays
/// under the smallest double's place once divided.
fn over_determinant(p: f64, q: f64, s: f64, first: f64) -> Option<f64> {
    let det = diff_of_products(p, s, q, q);
    let digits = det.is_normal() || (det.is_finite() && first.abs() >= 0.5);
    (digits && first != 0.0).then(|| det / first)
}

/// Cyclic Jacobi's sweeps at most.
const SWEEPS: usize = 100;
/// The off-diagonal entries' sum of squares at or below which the matrix counts as diagonal.
const DIAGONAL: f64 = 1e-300;

/// The eigenvalues of the symmetric `m`, ascending (`total_cmp`, equal ones in diagonal order), and their
/// eigenvectors as the columns of the second, by cyclic Jacobi rotations.
///
/// Each sweep first sums the off-diagonal squares row by row and stops at [`DIAGONAL`] or less, then turns every pair
/// p < q row by row whose entry is not zero; at most [`SWEEPS`] sweeps.
pub fn sym_eigen<const N: usize>(m: [[f64; N]; N]) -> ([f64; N], [[f64; N]; N]) {
    let mut a = m;
    let mut v = [[0.0; N]; N];
    for (i, row) in v.iter_mut().enumerate() {
        row[i] = 1.0;
    }
    for _ in 0..SWEEPS {
        let off: f64 = (0..N)
            .flat_map(|i| (0..N).filter(move |j| *j != i).map(move |j| (i, j)))
            .map(|(i, j)| a[i][j] * a[i][j])
            .sum();
        if off <= DIAGONAL {
            break;
        }
        for p in 0..N {
            for q in p + 1..N {
                if a[p][q] == 0.0 {
                    continue;
                }
                let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
                let t = if theta == 0.0 {
                    1.0
                } else {
                    theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt())
                };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                turn_columns(&mut a, p, q, c, s);
                let (rp, rq) = (a[p], a[q]);
                for k in 0..N {
                    a[p][k] = c * rp[k] - s * rq[k];
                    a[q][k] = s * rp[k] + c * rq[k];
                }
                turn_columns(&mut v, p, q, c, s);
            }
        }
    }
    let mut order: [usize; N] = std::array::from_fn(|i| i);
    order.sort_by(|&i, &j| a[i][i].total_cmp(&a[j][j]));
    let values = order.map(|i| a[i][i]);
    let vectors = std::array::from_fn(|r| order.map(|i| v[r][i]));
    (values, vectors)
}

/// Columns p and q of `m` turned by (c, s): p ← c·p − s·q, q ← s·p + c·q.
fn turn_columns<const N: usize>(m: &mut [[f64; N]; N], p: usize, q: usize, c: f64, s: f64) {
    for row in m.iter_mut() {
        let (mp, mq) = (row[p], row[q]);
        row[p] = c * mp - s * mq;
        row[q] = s * mp + c * mq;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_singular_or_nan_pivot_has_no_solution() {
        let singular = [[1.0, 2.0], [2.0, 4.0]];
        assert_eq!(solve(singular, [1.0, 2.0], Pivot::Exact), None);
        assert_eq!(
            solve([[f64::NAN, 0.0], [0.0, 1.0]], [1.0, 1.0], Pivot::Exact),
            None
        );
        // Above zero but not above the rule's share.
        let thin = [[1.0, 0.0], [0.0, 1e-13]];
        assert_eq!(solve(thin, [1.0, 1.0], Pivot::Exact), Some([1.0, 1e13]));
        assert_eq!(
            solve(thin, [1.0, 1.0], Pivot::RelativeToDiagonal(1e-12)),
            None
        );
        assert_eq!(
            solve(thin, [1.0, 1.0], Pivot::RelativeToLargest(1e-12)),
            None
        );
        assert_eq!(solve(thin, [1.0, 1.0], Pivot::Absolute(1e-12)), None);
        assert_eq!(
            solve(thin, [1.0, 1.0], Pivot::Absolute(1e-14)),
            Some([1.0, 1e13])
        );
    }

    #[test]
    fn the_rules_read_the_matrix_before_elimination() {
        let a = [[2.0, -8.0], [3.0, -0.5]];
        assert_eq!(Pivot::Exact.threshold(&a), 0.0);
        assert_eq!(Pivot::Absolute(0.25).threshold(&a), 0.25);
        assert_eq!(Pivot::RelativeToDiagonal(0.5).threshold(&a), 1.0);
        assert_eq!(Pivot::RelativeToLargest(0.5).threshold(&a), 4.0);
        assert!(
            Pivot::RelativeToLargest(0.5)
                .threshold(&[[1.0, f64::NAN], [0.0, 1.0]])
                .is_nan()
        );
    }

    #[test]
    fn a_solution_that_is_not_finite_is_none() {
        assert_eq!(
            solve([[1e-300, 0.0], [0.0, 1.0]], [1e300, 1.0], Pivot::Exact),
            None
        );
    }

    #[test]
    fn the_jacobi_eigenvectors_diagonalise_a_symmetric_matrix() {
        let m = [[4.0, 1.0, 0.5], [1.0, 3.0, 0.25], [0.5, 0.25, 1.0]];
        let (values, vectors) = sym_eigen(m);
        assert!(values[0] <= values[1] && values[1] <= values[2]);
        for k in 0..3 {
            let v = [vectors[0][k], vectors[1][k], vectors[2][k]];
            for i in 0..3 {
                let mv = m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2];
                assert!((mv - values[k] * v[i]).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn a_diagonal_matrix_is_its_own_answer() {
        let (values, vectors) = sym_eigen([[3.0, 0.0], [0.0, -1.0]]);
        assert_eq!(values, [-1.0, 3.0]);
        assert_eq!(vectors, [[0.0, 1.0], [1.0, 0.0]]);
        let e = sym2_eigen(3.0, 0.0, -1.0);
        assert_eq!((e.larger, e.smaller, e.angle), (3.0, -1.0, 0.0));
    }

    #[test]
    fn the_2x2_s_axis_is_its_larger_eigenvector() {
        // [[2, 1], [1, 2]]: 3 along (1, 1), 1 along (1, −1).
        let e = sym2_eigen(2.0, 1.0, 2.0);
        assert_eq!((e.larger, e.smaller), (3.0, 1.0));
        assert_eq!(e.angle, kentos_num::PI / 4.0);
    }
}
