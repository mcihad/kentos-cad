//! Dense square systems (docs/adr/9406 §2): a matrix row by row in one `Vec`, its Cholesky factor (solve, inverse)
//! and its LU factors with partial pivoting, factored once and solved for any number of right sides.
//!
//! Each is IEEE 754 arithmetic in the order written here, so its answer is the same double on every platform and an
//! independent reference (`fixtures/linalg/v1/dense.json`) takes the same steps. A Cholesky factor subtracts each
//! product from its entry in turn, and so do its substitutions (the survey adjustment's, the GNSS sessions', the point
//! cloud network's order). LU takes the last of equal pivots, leaves a row whose multiplier is zero as it is and
//! subtracts a row's products in column order (the georeference's and the profile proposal's). The loops run over
//! slices, so the hot ones (a Kriging cell's solve) carry no bounds checks. Whether a pivot is too small is the
//! caller's rule, named: [`Definite`] for a Cholesky factor, [`Pivot`] for LU.

use std::ops::{Index, IndexMut};

use crate::small::{Pivot, largest_size, pivot_row};

/// A square matrix, row by row in one `Vec`.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Dense {
    n: usize,
    a: Vec<f64>,
}

impl Dense {
    /// The `n` × `n` zero matrix.
    pub fn new(n: usize) -> Dense {
        Dense {
            n,
            a: vec![0.0; n * n],
        }
    }

    /// `rows`, `n` × `n` row by row; none when it is not that long.
    pub fn from_rows(n: usize, rows: Vec<f64>) -> Option<Dense> {
        (rows.len() == n * n).then_some(Dense { n, a: rows })
    }

    /// The `n` × `n` matrix whose entry (i, j) is `f(i, j)`, taken row by row.
    pub fn from_fn(n: usize, mut f: impl FnMut(usize, usize) -> f64) -> Dense {
        Dense {
            n,
            a: (0..n * n).map(|k| f(k / n, k % n)).collect(),
        }
    }

    /// Its number of rows and of columns.
    pub fn size(&self) -> usize {
        self.n
    }

    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.a[i * self.n + j]
    }

    pub fn set(&mut self, i: usize, j: usize, v: f64) {
        self.a[i * self.n + j] = v;
    }

    /// Entry (i, j) plus `v`.
    pub fn add(&mut self, i: usize, j: usize, v: f64) {
        self.a[i * self.n + j] += v;
    }

    pub fn row(&self, i: usize) -> &[f64] {
        &self.a[i * self.n..(i + 1) * self.n]
    }

    pub fn row_mut(&mut self, i: usize) -> &mut [f64] {
        &mut self.a[i * self.n..(i + 1) * self.n]
    }

    /// The entries row by row.
    pub fn as_slice(&self) -> &[f64] {
        &self.a
    }

    pub fn into_vec(self) -> Vec<f64> {
        self.a
    }
}

impl Index<(usize, usize)> for Dense {
    type Output = f64;

    fn index(&self, (i, j): (usize, usize)) -> &f64 {
        &self.a[i * self.n + j]
    }
}

impl IndexMut<(usize, usize)> for Dense {
    fn index_mut(&mut self, (i, j): (usize, usize)) -> &mut f64 {
        &mut self.a[i * self.n + j]
    }
}

/// When a Cholesky pivot, a diagonal entry less the squares of its row's earlier factors, shows that the matrix is
/// not positive definite. A pivot is used only when it is above the rule's threshold, so a NaN never is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Definite {
    /// Above zero.
    Positive,
    /// Above this share of its own diagonal entry.
    RelativeToOwn(f64),
    /// Above this share of the largest diagonal entry's size, read before factoring.
    RelativeToLargest(f64),
}

/// L of the `n` × `n` symmetric `a` (its lower triangle read) written into the zeroed `l`, column by column: each
/// pivot is its diagonal entry less its row's squares, each entry below it that entry less its two rows' products,
/// subtracted in column order. The first column whose pivot `rule` refuses is the error.
pub(crate) fn cholesky_into(
    a: &[f64],
    n: usize,
    l: &mut [f64],
    rule: Definite,
) -> Result<(), usize> {
    let largest = match rule {
        Definite::RelativeToLargest(share) => share * largest_size((0..n).map(|i| a[i * n + i])),
        Definite::Positive | Definite::RelativeToOwn(_) => 0.0,
    };
    for k in 0..n {
        let (upper, lower) = l.split_at_mut((k + 1) * n);
        let row_k = &mut upper[k * n..];
        let own = a[k * n + k];
        let s = row_k[..k].iter().fold(own, |s, v| s - v * v);
        let least = match rule {
            Definite::Positive => 0.0,
            Definite::RelativeToOwn(share) => share * own,
            Definite::RelativeToLargest(_) => largest,
        };
        if !(s > least) {
            return Err(k);
        }
        let d = s.sqrt();
        row_k[k] = d;
        let row_k = &row_k[..k];
        for (i, row_i) in (k + 1..n).zip(lower.chunks_exact_mut(n)) {
            let t = row_i[..k]
                .iter()
                .zip(row_k)
                .fold(a[i * n + k], |t, (x, y)| t - x * y);
            row_i[k] = t / d;
        }
    }
    Ok(())
}

/// `y` overwritten by L⁻¹·y for the `n` × `n` lower triangular `l`: each row's products subtracted in order, then
/// divided by its diagonal.
pub(crate) fn forward_into(l: &[f64], n: usize, y: &mut [f64]) {
    // `chunks_exact` takes no size 0; a system of no unknowns has nothing to substitute.
    if n == 0 {
        return;
    }
    for (i, row) in l.chunks_exact(n).enumerate() {
        let (done, rest) = y.split_at_mut(i);
        let t = row[..i]
            .iter()
            .zip(done.iter())
            .fold(rest[0], |t, (a, b)| t - a * b);
        rest[0] = t / row[i];
    }
}

/// L⁻¹ of the `n` × `n` lower triangular `l` written into the zeroed `w`, column by column: entry (r, c) is (δ − its
/// row's products with the column's entries above, subtracted in order) over L's diagonal. The same steps as forward
/// substitution on the unit vectors, so the same bits.
pub(crate) fn lower_inverse_into(l: &[f64], n: usize, w: &mut [f64]) {
    for c in 0..n {
        for r in c..n {
            let mut s = if r == c { 1.0 } else { 0.0 };
            for k in c..r {
                s -= l[r * n + k] * w[k * n + c];
            }
            w[r * n + c] = s / l[r * n + r];
        }
    }
}

/// A lower triangular Cholesky factor L of A = L·Lᵀ, row by row.
#[derive(Clone, Debug, PartialEq)]
pub struct Cholesky {
    n: usize,
    l: Vec<f64>,
}

impl Cholesky {
    /// The factor of the symmetric `a` (its lower triangle read), or the first column whose pivot `rule` refuses: the
    /// unknown the equations do not determine.
    pub fn factor(a: &Dense, rule: Definite) -> Result<Cholesky, usize> {
        let n = a.n;
        let mut l = vec![0.0; n * n];
        cholesky_into(&a.a, n, &mut l, rule)?;
        Ok(Cholesky { n, l })
    }

    pub fn size(&self) -> usize {
        self.n
    }

    /// L's entry (i, j); zero above the diagonal.
    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.l[i * self.n + j]
    }

    /// x with A·x = b.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let mut y = b.to_vec();
        self.solve_in_place(&mut y);
        y
    }

    /// `y` overwritten by x with A·x = y: forward with L, then back with Lᵀ, each row's products subtracted in order.
    pub fn solve_in_place(&self, y: &mut [f64]) {
        let n = self.n;
        forward_into(&self.l, n, y);
        for i in (0..n).rev() {
            let mut t = y[i];
            for j in i + 1..n {
                t -= self.l[j * n + i] * y[j];
            }
            y[i] = t / self.l[i * n + i];
        }
    }

    /// `y` overwritten by L⁻¹·y (a whitened vector).
    pub fn forward(&self, y: &mut [f64]) {
        forward_into(&self.l, self.n, y);
    }

    /// L⁻¹, lower triangular, column by column: entry (r, c) is (δ − its row's products with the column's entries
    /// above, subtracted in order) over L's diagonal.
    pub fn lower_inverse(&self) -> Dense {
        let n = self.n;
        let mut w = vec![0.0; n * n];
        lower_inverse_into(&self.l, n, &mut w);
        Dense { n, a: w }
    }

    /// A⁻¹ = L⁻ᵀ·L⁻¹, symmetric: entry (i, j) for j ≤ i is the sum over k ≥ i of L⁻¹'s (k, i) times its (k, j).
    pub fn inverse(&self) -> Dense {
        let n = self.n;
        let w = self.lower_inverse();
        let mut q = Dense::new(n);
        for i in 0..n {
            for j in 0..=i {
                let mut t = 0.0;
                for k in i..n {
                    t += w.a[k * n + i] * w.a[k * n + j];
                }
                q.a[i * n + j] = t;
                q.a[j * n + i] = t;
            }
        }
        q
    }
}

/// The LU factors of a square matrix with partial pivoting, in place: L (unit, below the diagonal) and U, and the
/// rows' order. Factored once, solved for any number of right sides.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lu {
    n: usize,
    lu: Vec<f64>,
    piv: Vec<usize>,
}

impl Lu {
    /// The factors of `a` (its storage reused), or none when a pivot is not above `pivot`'s threshold.
    ///
    /// In each column the pivot is the entry largest by size at or below the diagonal, the last of equal ones (a NaN
    /// counts as the largest and is refused), and the rows swap whole. A row whose multiplier is zero is left as it
    /// is, as exact arithmetic leaves it.
    pub fn factor(a: Dense, pivot: Pivot) -> Option<Lu> {
        let Dense { n, a: mut lu } = a;
        let least = pivot.threshold_of(&lu, n);
        let mut piv: Vec<usize> = (0..n).collect();
        for k in 0..n {
            let p = pivot_row(k, n, |r| lu[r * n + k].abs());
            if !(lu[p * n + k].abs() > least) {
                return None;
            }
            if p != k {
                let (top, bottom) = lu.split_at_mut(p * n);
                top[k * n..(k + 1) * n].swap_with_slice(&mut bottom[..n]);
                piv.swap(k, p);
            }
            let (top, bottom) = lu.split_at_mut((k + 1) * n);
            let pivot_row = &top[k * n..];
            let d = pivot_row[k];
            let right = &pivot_row[k + 1..];
            for row in bottom.chunks_exact_mut(n) {
                let f = row[k] / d;
                row[k] = f;
                if f != 0.0 {
                    for (x, y) in row[k + 1..].iter_mut().zip(right) {
                        *x -= f * y;
                    }
                }
            }
        }
        Some(Lu { n, lu, piv })
    }

    pub fn size(&self) -> usize {
        self.n
    }

    /// `b` overwritten by x with A·x = b (`tmp` reused): b in the rows' order, then forward with L (a zero multiplier
    /// skipped, as elimination skips it) and back with U, each row's products subtracted in column order. A value
    /// that is not finite is left for the caller to read.
    ///
    /// A skipped product is subtracted as +0, which leaves every value as it is (−0 too), so the loop has no branch.
    pub fn solve(&self, b: &mut [f64], tmp: &mut Vec<f64>) {
        let n = self.n;
        if n == 0 {
            return;
        }
        tmp.clear();
        tmp.extend(self.piv.iter().map(|&p| b[p]));
        for (r, row) in self.lu.chunks_exact(n).enumerate() {
            let (done, rest) = tmp.split_at_mut(r);
            rest[0] = row[..r]
                .iter()
                .zip(done.iter())
                .fold(rest[0], |s, (f, t)| s - if *f != 0.0 { f * t } else { 0.0 });
        }
        for (r, row) in self.lu.chunks_exact(n).enumerate().rev() {
            let (head, done) = tmp.split_at_mut(r + 1);
            let s = row[r + 1..]
                .iter()
                .zip(done.iter())
                .fold(head[r], |s, (u, t)| s - u * t);
            head[r] = s / row[r];
        }
        b[..n].copy_from_slice(&tmp[..n]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spd() -> Dense {
        Dense::from_rows(3, vec![4.0, 2.0, 0.6, 2.0, 5.0, 1.0, 0.6, 1.0, 3.0]).expect("3 × 3")
    }

    #[test]
    fn a_small_system_solves_and_inverts() {
        let a = spd();
        let f = Cholesky::factor(&a, Definite::RelativeToOwn(1e-10)).expect("positive definite");
        let x = f.solve(&[1.0, 2.0, 3.0]);
        for i in 0..3 {
            let b: f64 = (0..3).map(|j| a.get(i, j) * x[j]).sum();
            assert!((b - [1.0, 2.0, 3.0][i]).abs() < 1e-14);
        }
        let q = f.inverse();
        for i in 0..3 {
            for j in 0..3 {
                let e: f64 = (0..3).map(|k| a.get(i, k) * q.get(k, j)).sum();
                assert!((e - f64::from(u8::from(i == j))).abs() < 1e-14);
            }
        }
    }

    #[test]
    fn a_singular_system_names_its_first_free_unknown() {
        let a = Dense::from_rows(2, vec![1.0, 1.0, 1.0, 1.0]).expect("2 × 2");
        assert_eq!(
            Cholesky::factor(&a, Definite::RelativeToOwn(1e-10)).err(),
            Some(1)
        );
        assert_eq!(Cholesky::factor(&a, Definite::Positive).err(), Some(1));
        let nan = Dense::from_rows(1, vec![f64::NAN]).expect("1 × 1");
        assert_eq!(Cholesky::factor(&nan, Definite::Positive).err(), Some(0));
    }

    #[test]
    fn lu_solves_and_refuses() {
        let a =
            Dense::from_rows(3, vec![2.0, 1.0, 1.0, 1.0, 3.0, 2.0, 1.0, 0.0, 0.0]).expect("3 × 3");
        let lu = Lu::factor(a, Pivot::RelativeToLargest(1e-13)).expect("regular");
        let mut b = vec![4.0, 5.0, 6.0];
        lu.solve(&mut b, &mut Vec::new());
        // 2x + y + z = 4, x + 3y + 2z = 5, x = 6.
        assert!((b[0] - 6.0).abs() < 1e-12);
        assert!((2.0 * b[0] + b[1] + b[2] - 4.0).abs() < 1e-12);
        assert!((b[0] + 3.0 * b[1] + 2.0 * b[2] - 5.0).abs() < 1e-12);
        let singular = Dense::from_rows(2, vec![1.0, 2.0, 2.0, 4.0]).expect("2 × 2");
        assert!(Lu::factor(singular, Pivot::RelativeToLargest(1e-13)).is_none());
        assert!(Lu::factor(Dense::new(2), Pivot::Exact).is_none());
    }

    /// The architectural bonds factor an empty Gram matrix when every shift is held.
    #[test]
    fn a_system_of_no_unknowns_solves_to_nothing() {
        let empty = Dense::new(0);
        let f = Cholesky::factor(&empty, Definite::RelativeToOwn(1e-9)).expect("nothing refused");
        assert!(f.solve(&[]).is_empty());
        assert_eq!(f.inverse().size(), 0);
        let lu = Lu::factor(empty, Pivot::RelativeToLargest(1e-13)).expect("nothing refused");
        let mut b: Vec<f64> = Vec::new();
        lu.solve(&mut b, &mut Vec::new());
        assert!(b.is_empty());
    }

    #[test]
    fn a_dense_matrix_is_read_row_by_row() {
        let mut a = Dense::from_fn(2, |i, j| (10 * i + j) as f64);
        assert_eq!(a.as_slice(), &[0.0, 1.0, 10.0, 11.0]);
        assert_eq!((a[(1, 0)], a.row(1)), (10.0, &[10.0, 11.0][..]));
        a.row_mut(0).copy_from_slice(&[5.0, 6.0]);
        assert_eq!(a.as_slice(), &[5.0, 6.0, 10.0, 11.0]);
        assert!(Dense::from_rows(2, vec![0.0; 3]).is_none());
    }
}
