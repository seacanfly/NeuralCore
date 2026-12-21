//! Versioned snapshot encoding, restore and durable local storage.

mod snapshot;
mod store;

pub use snapshot::{
    MigratedSnapshot, MigrationReport, RestoredNetwork, SnapshotCodec, SnapshotError,
    SnapshotLimits,
};
pub use store::{
    CommitReport, DurabilityConfirmation, LoadedSnapshot, MigrationCommitReport, RecoveryReport, SnapshotSlot,
    SnapshotStore, SnapshotStoreError,
};
