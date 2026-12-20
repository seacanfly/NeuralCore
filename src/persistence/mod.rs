//! Versioned snapshot encoding and restore.

mod snapshot;

pub use snapshot::{RestoredNetwork, SnapshotCodec, SnapshotError, SnapshotLimits};
