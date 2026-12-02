//! The normal equations of an adjustment (docs/adr/0203 §4): a dense symmetric matrix and its Cholesky factor
//! (kentos-linalg's, docs/adr/9406) under the ADR's pivot rule: a diagonal not above 1e-10 of the column's own is a
//! datum defect, named by its unknown. Plane and levelling networks are small (at most [`super::MAX_UNKNOWNS`]
//! unknowns); a GNSS network's are sparse (kentos-linalg's envelope, docs/adr/4560).

use kentos_linalg::{Cholesky, Definite, Dense, EnvelopeInverse};

/// A pivot not above this share of its column's diagonal: the unknown is not determined.
pub(crate) const PIVOT: f64 = 1e-10;

/// The inverse of a normal matrix as the statistics read it: its size and an entry (docs/adr/4560: a sparse one holds
/// only the entries its factor's pattern covers, every one an observation or a station reads).
pub(crate) trait Inverse {
    fn size(&self) -> usize;
    fn get(&self, i: usize, j: usize) -> f64;
}

impl Inverse for Dense {
    fn size(&self) -> usize {
        Dense::size(self)
    }

    fn get(&self, i: usize, j: usize) -> f64 {
        Dense::get(self, i, j)
    }
}

/// The entries within the envelope; one outside it is NaN, so that a slip shows.
impl Inverse for EnvelopeInverse {
    fn size(&self) -> usize {
        EnvelopeInverse::size(self)
    }

    fn get(&self, i: usize, j: usize) -> f64 {
        EnvelopeInverse::get(self, i, j)
    }
}

/// A square symmetric matrix, row by row, factored under the adjustment's rule.
#[derive(Clone, Debug, PartialEq)]
pub struct Normal(Dense);

impl Normal {
    pub fn new(m: usize) -> Normal {
        Normal(Dense::new(m))
    }

    pub fn size(&self) -> usize {
        self.0.size()
    }

    pub fn get(&self, i: usize, j: usize) -> f64 {
        self.0.get(i, j)
    }

    pub fn add(&mut self, i: usize, j: usize, v: f64) {
        self.0.add(i, j, v);
    }

    /// Its Cholesky factor, or the first unknown whose pivot is not above [`PIVOT`] times its own diagonal.
    pub fn cholesky(&self) -> Result<Cholesky, usize> {
        Cholesky::factor(&self.0, Definite::RelativeToOwn(PIVOT))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_singular_system_names_its_first_free_unknown() {
        let mut n = Normal::new(2);
        for (i, j, v) in [(0, 0, 1.0), (0, 1, 1.0), (1, 0, 1.0), (1, 1, 1.0)] {
            n.add(i, j, v);
        }
        assert_eq!(n.cholesky().err(), Some(1));
        // Above zero but not above 1e-10 of its own diagonal: the rule is the adjustment's, not merely positive.
        let mut near = Normal::new(2);
        for (i, j, v) in [(0, 0, 1.0), (0, 1, 1.0), (1, 0, 1.0), (1, 1, 1.0 + 1e-12)] {
            near.add(i, j, v);
        }
        assert_eq!(near.cholesky().err(), Some(1));
    }
}
