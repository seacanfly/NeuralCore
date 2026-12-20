//! Sparse graph storage and event propagation.

mod ids;
mod sparse;

pub use sparse::SparseGraph;
pub(crate) use sparse::ContinuationLease;
