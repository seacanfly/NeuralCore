//! Sparse graph storage and event propagation.

mod ids;
mod sparse;
mod snapshot;

pub use sparse::SparseGraph;
pub use snapshot::GraphSnapshotError;
pub(crate) use snapshot::SparseGraphSnapshot;
pub(crate) use sparse::ContinuationLease;
pub(crate) use snapshot::IdSnapshot;
