//! Sparse symmetric systems (docs/adr/9406 §2): a matrix kept within its envelope with its Cholesky factor and the
//! inverse's entries there (`envelope`), the order of the unknowns that keeps the envelope narrow (`order`), and the
//! factor of sparse rows' Gram matrix, which keeps a row only while it is independent of the ones before (`gram`).
//!
//! As in `dense`, each is IEEE 754 arithmetic in the order written here, so its answer is the same double on every
//! platform and an independent reference (`fixtures/linalg/v1/sparse.json`) takes the same steps. Whether a pivot is
//! too small is the caller's rule, named: a [`Definite`](crate::Definite).

mod envelope;
mod gram;
mod order;

pub use envelope::{Envelope, EnvelopeFactor, EnvelopeInverse};
pub use gram::{GramFactor, SparseRow};
pub use order::reverse_cuthill_mckee;
