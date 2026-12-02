//! A symmetric matrix kept by rows within its envelope (each row from its first non-zero column to the diagonal), its
//! Cholesky factor, which fills nothing outside the envelope, and the inverse's entries within the envelope by the
//! Takahashi equations (Takahashi, Fagan and Chin 1973: the sparse inverse subset on the factor's pattern), the inverse
//! itself never formed. A large survey network's normal equations are kept so (docs/adr/4560): every entry its
//! statistics read lies within the envelope.

use crate::dense::Definite;
use crate::small::largest_size;

/// A symmetric matrix kept by rows within its envelope: row `i` holds columns `first[i]..=i`.
#[derive(Clone, Debug, PartialEq)]
pub struct Envelope {
    first: Vec<usize>,
    start: Vec<usize>,
    a: Vec<f64>,
}

impl Envelope {
    /// The entries an envelope of rows starting at `first` holds (a `first[i]` past `i` taken as `i`).
    pub fn entries(first: &[usize]) -> usize {
        first
            .iter()
            .enumerate()
            .map(|(i, &f)| i + 1 - f.min(i))
            .sum()
    }

    /// The zero matrix whose row `i` holds columns `first[i]..=i` (a `first[i]` past `i` taken as `i`).
    pub fn new(mut first: Vec<usize>) -> Envelope {
        let mut start = Vec::with_capacity(first.len() + 1);
        let mut at = 0usize;
        for (i, f) in first.iter_mut().enumerate() {
            *f = (*f).min(i);
            start.push(at);
            at += i + 1 - *f;
        }
        start.push(at);
        Envelope {
            first,
            start,
            a: vec![0.0; at],
        }
    }

    /// Its number of rows and of columns.
    pub fn size(&self) -> usize {
        self.first.len()
    }

    fn at(&self, i: usize, j: usize) -> Option<usize> {
        let (r, c) = if i >= j { (i, j) } else { (j, i) };
        (c >= self.first[r]).then(|| self.start[r] + c - self.first[r])
    }

    /// Adds `v` at (i, j) and (j, i); an entry outside the envelope is a caller's slip and is not kept.
    pub fn add(&mut self, i: usize, j: usize, v: f64) {
        debug_assert!(self.at(i, j).is_some(), "({i}, {j}) outside the envelope");
        if let Some(k) = self.at(i, j) {
            self.a[k] += v;
        }
    }

    /// The row's stored part: columns `first[i]..=i`.
    fn row(&self, i: usize) -> &[f64] {
        &self.a[self.start[i]..self.start[i + 1]]
    }

    /// Its Cholesky factor in the same envelope, worked in place row by row: an entry is itself less its two rows'
    /// products, subtracted in column order, over the earlier row's diagonal; a diagonal is itself less its row's
    /// squares, and its square root is taken. The first row whose pivot `rule` refuses is the error: the unknown (in
    /// this order) the equations do not determine.
    pub fn cholesky(mut self, rule: Definite) -> Result<EnvelopeFactor, usize> {
        let n = self.size();
        let largest = match rule {
            Definite::RelativeToLargest(share) => {
                share * largest_size((0..n).map(|i| self.a[self.start[i + 1] - 1]))
            }
            Definite::Positive | Definite::RelativeToOwn(_) => 0.0,
        };
        for i in 0..n {
            let fi = self.first[i];
            let ri = self.start[i];
            for j in fi..i {
                let fj = self.first[j];
                let rj = self.start[j];
                let mut s = self.a[ri + j - fi];
                for k in fi.max(fj)..j {
                    s -= self.a[ri + k - fi] * self.a[rj + k - fj];
                }
                self.a[ri + j - fi] = s / self.a[rj + j - fj];
            }
            let diagonal = self.a[ri + i - fi];
            let mut s = diagonal;
            for k in fi..i {
                let v = self.a[ri + k - fi];
                s -= v * v;
            }
            let least = match rule {
                Definite::Positive => 0.0,
                Definite::RelativeToOwn(share) => share * diagonal,
                Definite::RelativeToLargest(_) => largest,
            };
            if !(s > least) {
                return Err(i);
            }
            self.a[ri + i - fi] = s.sqrt();
        }
        Ok(EnvelopeFactor { l: self })
    }
}

/// A lower triangular Cholesky factor L of N = L·Lᵀ within N's envelope.
#[derive(Clone, Debug, PartialEq)]
pub struct EnvelopeFactor {
    l: Envelope,
}

impl EnvelopeFactor {
    pub fn size(&self) -> usize {
        self.l.size()
    }

    /// L's entry (i, j): zero outside the envelope and above the diagonal.
    pub fn get(&self, i: usize, j: usize) -> f64 {
        if j > i {
            return 0.0;
        }
        self.l.at(i, j).map_or(0.0, |k| self.l.a[k])
    }

    fn diagonal(&self, i: usize) -> f64 {
        self.l.a[self.l.start[i + 1] - 1]
    }

    /// x with N·x = b: forward with L, each row's products subtracted in order, then back with Lᵀ, each row's value
    /// divided by its diagonal and then taken from the rows it reaches.
    pub fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.l.size();
        let mut y = b.to_vec();
        for i in 0..n {
            let fi = self.l.first[i];
            let row = self.l.row(i);
            let mut t = y[i];
            for k in fi..i {
                t -= row[k - fi] * y[k];
            }
            y[i] = t / row[i - fi];
        }
        for i in (0..n).rev() {
            let fi = self.l.first[i];
            let row = self.l.row(i);
            y[i] /= row[i - fi];
            let yi = y[i];
            for k in fi..i {
                y[k] -= row[k - fi] * yi;
            }
        }
        y
    }

    /// N⁻¹'s entries within the envelope by the Takahashi equations: from the last column back, for i > j in column
    /// j's pattern Zᵢⱼ = −Σₖ Lₖⱼ·Zᵢₖ / Lⱼⱼ and Zⱼⱼ = (1/Lⱼⱼ − Σₖ Lₖⱼ·Zₖⱼ) / Lⱼⱼ, k over the rows below j whose envelope
    /// reaches column j, ascending (every Zᵢₖ they read lies within the envelope and is already known).
    pub fn inverse(&self) -> EnvelopeInverse {
        let n = self.l.size();
        // Column j's rows below the diagonal: i > j with first[i] ≤ j, ascending.
        let mut count = vec![0usize; n + 1];
        for (i, &f) in self.l.first.iter().enumerate() {
            for j in f..i {
                count[j + 1] += 1;
            }
        }
        for j in 0..n {
            count[j + 1] += count[j];
        }
        let mut rows = vec![0u32; count[n]];
        let mut fill = count.clone();
        for (i, &f) in self.l.first.iter().enumerate() {
            for j in f..i {
                rows[fill[j]] = u32::try_from(i).unwrap_or(u32::MAX);
                fill[j] += 1;
            }
        }
        let mut z = Envelope {
            first: self.l.first.clone(),
            start: self.l.start.clone(),
            a: vec![0.0; self.l.a.len()],
        };
        let entry = |e: &Envelope, i: usize, j: usize| e.at(i, j).map_or(0.0, |k| e.a[k]);
        for j in (0..n).rev() {
            let below = &rows[count[j]..count[j + 1]];
            let ljj = self.diagonal(j);
            let lkj = |k: usize| self.l.a[self.l.start[k] + j - self.l.first[k]];
            for &i in below {
                let i = i as usize;
                let mut s = 0.0;
                for &k in below {
                    let k = k as usize;
                    s += lkj(k) * entry(&z, i, k);
                }
                let at = z.start[i] + j - z.first[i];
                z.a[at] = -s / ljj;
            }
            let mut s = 0.0;
            for &k in below {
                let k = k as usize;
                s += lkj(k) * z.a[z.start[k] + j - z.first[k]];
            }
            let at = z.start[j + 1] - 1;
            z.a[at] = (1.0 / ljj - s) / ljj;
        }
        EnvelopeInverse { z }
    }
}

/// The entries of N⁻¹ within N's envelope.
#[derive(Clone, Debug, PartialEq)]
pub struct EnvelopeInverse {
    z: Envelope,
}

impl EnvelopeInverse {
    pub fn size(&self) -> usize {
        self.z.size()
    }

    /// An entry within the envelope; one outside it is not held (NaN, so that a slip shows).
    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.z.at(i, j).map_or(f64::NAN, |k| self.z.a[k])
    }
}
