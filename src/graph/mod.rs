//! Sparse graph storage and event propagation.

mod ids;
mod snapshot;
mod sparse;
mod weight_overlay;

pub use snapshot::GraphSnapshotError;
pub(crate) use snapshot::IdSnapshot;
pub(crate) use snapshot::SparseGraphSnapshot;
pub(crate) use sparse::ContinuationLease;
pub use sparse::SparseGraph;
pub(crate) use weight_overlay::SynapseWeightOverlay;
