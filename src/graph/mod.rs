//! Sparse graph storage and event propagation.

mod ids;
mod snapshot;
mod sparse;

pub use snapshot::GraphSnapshotError;
pub(crate) use snapshot::IdSnapshot;
pub(crate) use snapshot::SparseGraphSnapshot;
pub(crate) use sparse::ContinuationLease;
pub use sparse::SparseGraph;
