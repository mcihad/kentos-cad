//! The factor of sparse rows' Gram matrix `G = J·Jᵀ`: a sparse LDLᵀ built row by row in the rows' order. A row's pivot
//! is the square of its distance from the span of the rows kept before it, so a row whose pivot the rule refuses
//! repeats them and is not kept: the same test as Gram–Schmidt in the same order, at the cost of the factor's fill
//! rather than of a dense basis. A row's entries of the factor come from a sparse forward solve over the kept rows it
//! reaches. The constraint solver's rows are so (docs/adr/0334 §4): each has a constraint's few unknowns, so `G` is as
//! sparse as the drawing's connections.

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::dense::Definite;
use crate::small::largest_size;

/// A sparse row: (column, value), columns ascending, each once.
pub type SparseRow = Vec<(usize, f64)>;

/// Two rows' product: the products of their shared columns added in column order, from +0.
fn dot(a: &[(usize, f64)], b: &[(usize, f64)]) -> f64 {
    let (mut i, mut j, mut s) = (0, 0, 0.0);
    while i < a.len() && j < b.len() {
        match a[i].0.cmp(&b[j].0) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                s += a[i].1 * b[j].1;
                i += 1;
                j += 1;
            }
        }
    }
    s
}

/// Whether a row has a length: its square is above nought and finite.
fn has_length(own: f64) -> bool {
    own.is_finite() && own != 0.0
}

/// The factor of the kept rows, and which rows were kept, dropped (their pivot refused) or had no length.
#[derive(Clone, Debug, PartialEq)]
pub struct GramFactor {
    /// Per kept row (by position in `kept`): its column of `L` below the diagonal, (position, value) ascending.
    below: Vec<Vec<(usize, f64)>>,
    pivots: Vec<f64>,
    kept: Vec<usize>,
    dropped: Vec<usize>,
    zero: Vec<usize>,
}

impl GramFactor {
    /// Factors `rows`, each over `columns` columns, in order. A row whose square length is nought or not finite has no
    /// length; one whose pivot `rule` refuses (its own square length is its diagonal, and the largest is read over the
    /// rows that have a length) is dropped; the rest are kept.
    pub fn new(rows: &[SparseRow], columns: usize, rule: Definite) -> GramFactor {
        let largest = match rule {
            Definite::RelativeToLargest(share) => {
                share
                    * largest_size(
                        rows.iter()
                            .map(|row| dot(row, row))
                            .filter(|&own| has_length(own)),
                    )
            }
            Definite::Positive | Definite::RelativeToOwn(_) => 0.0,
        };
        let mut f = GramFactor {
            below: Vec::new(),
            pivots: Vec::new(),
            kept: Vec::new(),
            dropped: Vec::new(),
            zero: Vec::new(),
        };
        // Which kept rows touch each column.
        let mut touching: Vec<Vec<usize>> = vec![Vec::new(); columns];
        // The forward solve's scratch: values by kept position, whether set, and the positions to visit.
        let mut z: Vec<f64> = Vec::new();
        let mut set: Vec<bool> = Vec::new();
        let mut heap: BinaryHeap<Reverse<usize>> = BinaryHeap::new();
        let mut seen: Vec<usize> = Vec::new();
        for (i, row) in rows.iter().enumerate() {
            let own = dot(row, row);
            if !has_length(own) {
                f.zero.push(i);
                continue;
            }
            // g: the row's products with the kept rows it shares a column with.
            for &(c, _) in row {
                for &k in &touching[c] {
                    if !set[k] {
                        set[k] = true;
                        z[k] = dot(row, &rows[f.kept[k]]);
                        heap.push(Reverse(k));
                        seen.push(k);
                    }
                }
            }
            // L·z = g, column by column from the smallest; `z[k] / d_k` is the row's entry of `L`.
            let mut left = own;
            let mut entries: Vec<(usize, f64)> = Vec::new();
            while let Some(Reverse(k)) = heap.pop() {
                let zk = z[k];
                if zk == 0.0 {
                    continue;
                }
                let l = zk / f.pivots[k];
                left -= zk * l;
                entries.push((k, l));
                for &(j, ljk) in &f.below[k] {
                    if !set[j] {
                        set[j] = true;
                        z[j] = 0.0;
                        heap.push(Reverse(j));
                        seen.push(j);
                    }
                    z[j] -= ljk * zk;
                }
            }
            for &k in &seen {
                set[k] = false;
            }
            seen.clear();
            let least = match rule {
                Definite::Positive => 0.0,
                Definite::RelativeToOwn(share) => share * own,
                Definite::RelativeToLargest(_) => largest,
            };
            if !(left > least) {
                f.dropped.push(i);
                continue;
            }
            let at = f.kept.len();
            for &(k, l) in &entries {
                f.below[k].push((at, l));
            }
            f.below.push(Vec::new());
            f.pivots.push(left);
            f.kept.push(i);
            z.push(0.0);
            set.push(false);
            for &(c, _) in row {
                touching[c].push(at);
            }
        }
        f
    }

    /// The rank: how many rows were kept.
    pub fn rank(&self) -> usize {
        self.kept.len()
    }

    /// The kept rows, ascending.
    pub fn kept(&self) -> &[usize] {
        &self.kept
    }

    /// The rows the rule refused: in the span of the kept rows before them.
    pub fn dropped(&self) -> &[usize] {
        &self.dropped
    }

    /// The rows of no length (or of one that is not finite).
    pub fn zero(&self) -> &[usize] {
        &self.zero
    }

    /// Solves `G·y = b` over the kept rows (`b` by kept position): forward with L (a zero value skipped), divided by
    /// the pivots, then back with Lᵀ, each row's products summed (from −0, as an iterator's sum is) and subtracted
    /// once.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let mut y = b.to_vec();
        for k in 0..y.len() {
            let yk = y[k];
            if yk != 0.0 {
                for &(j, l) in &self.below[k] {
                    y[j] -= l * yk;
                }
            }
        }
        for (v, d) in y.iter_mut().zip(&self.pivots) {
            *v /= d;
        }
        for k in (0..y.len()).rev() {
            let s: f64 = self.below[k].iter().map(|&(j, l)| l * y[j]).sum();
            y[k] -= s;
        }
        y
    }

    /// The least-norm `x` with `J_kept·x = b`: `x = J_keptᵀ·G⁻¹·b`, each kept row's share added column by column.
    pub fn least_norm(&self, rows: &[SparseRow], b: &[f64], columns: usize) -> Vec<f64> {
        let y = self.solve(b);
        let mut x = vec![0.0; columns];
        for (k, &i) in self.kept.iter().enumerate() {
            for &(c, v) in &rows[i] {
                x[c] += y[k] * v;
            }
        }
        x
    }

    /// `v` less its part in the kept rows' span.
    pub fn null_part(&self, rows: &[SparseRow], v: &[f64]) -> Vec<f64> {
        let b: Vec<f64> = self
            .kept
            .iter()
            .map(|&i| rows[i].iter().map(|&(c, x)| x * v[c]).sum())
            .collect();
        let along = self.least_norm(rows, &b, v.len());
        v.iter().zip(along).map(|(a, b)| a - b).collect()
    }
}
