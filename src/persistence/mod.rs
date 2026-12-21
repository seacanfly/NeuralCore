//! Versioned snapshot encoding, restore and durable local storage.

mod snapshot;
mod store;

pub use snapshot::{RestoredNetwork, SnapshotCodec, SnapshotError, SnapshotLimits};
pub use store::{
    CommitReport, DurabilityConfirmation, LoadedSnapshot, RecoveryReport, SnapshotSlot,
    SnapshotStore, SnapshotStoreError,
};
