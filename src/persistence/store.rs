//! Crash-resilient local two-slot snapshot storage.
//!
//! The store delegates payload encoding and validation to SnapshotCodec's strict versioned codecs.
//! It never overwrites the only known-good generation.

use std::error::Error;
use std::fmt::{Display, Formatter};
use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};

use sha2::{Digest, Sha256};
use tempfile::Builder;

use super::snapshot::{
    MigrationReport, RestoredNetwork, SnapshotCodec, SnapshotError, SnapshotLimits,
};

const SLOT_A_NAME: &str = "snapshot.a.ncs";
const SLOT_B_NAME: &str = "snapshot.b.ncs";
const LOCK_NAME: &str = ".neuralcore-snapshot.lock";
const TEMP_PREFIX: &str = ".neuralcore-snapshot-";
const TEMP_SUFFIX: &str = ".tmp";
const ENVELOPE_OVERHEAD: usize = 64;

#[cfg(test)]
fn test_failpoint_enabled(name: &str) -> bool {
    std::env::var("NEURALCORE_M05_TEST_FAILPOINT").is_ok_and(|configured| configured == name)
}

#[cfg(test)]
fn test_failpoint(name: &str) -> io::Result<()> {
    if test_failpoint_enabled(name) {
        if std::env::var_os("NEURALCORE_M05_TEST_CRASH").is_some() {
            std::process::exit(86);
        }
        return Err(io::Error::other(format!(
            "injected M05-002 failpoint: {name}"
        )));
    }
    Ok(())
}

#[cfg(not(test))]
fn test_failpoint(_name: &str) -> io::Result<()> {
    Ok(())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SnapshotSlot {
    A,
    B,
}

impl SnapshotSlot {
    fn file_name(self) -> &'static str {
        match self {
            Self::A => SLOT_A_NAME,
            Self::B => SLOT_B_NAME,
        }
    }

    fn other(self) -> Self {
        match self {
            Self::A => Self::B,
            Self::B => Self::A,
        }
    }
}

impl Display for SnapshotSlot {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::A => f.write_str("A"),
            Self::B => f.write_str("B"),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DurabilityConfirmation {
    LinuxFileAndParentDirectorySync,
    WindowsMoveFileExWriteThrough,
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RecoveryReport {
    pub selected_slot: Option<SnapshotSlot>,
    pub rejected_slot: Option<SnapshotSlot>,
    pub rejection_reason: Option<String>,
}

#[derive(Debug)]
pub struct LoadedSnapshot {
    pub network: RestoredNetwork,
    pub slot: SnapshotSlot,
    /// SHA-256 of the exact selected envelope bytes, including its header/generation.
    pub envelope_sha256: [u8; 32],
    pub recovery: RecoveryReport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationCommitReport {
    pub source_generation: u64,
    pub committed_generation: u64,
    pub source_slot: SnapshotSlot,
    pub committed_slot: SnapshotSlot,
    pub source_envelope_sha256: [u8; 32],
    pub committed_envelope_sha256: [u8; 32],
    pub migration: MigrationReport,
    pub durability: DurabilityConfirmation,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CommitReport {
    pub generation: u64,
    pub slot: SnapshotSlot,
    /// SHA-256 of the exact committed envelope bytes, including its header/generation.
    pub envelope_sha256: [u8; 32],
    pub durability: DurabilityConfirmation,
}

#[derive(Debug)]
pub enum SnapshotStoreError {
    InvalidLimits(SnapshotError),
    Snapshot(SnapshotError),
    Io {
        operation: &'static str,
        source: io::Error,
    },
    NoValidSnapshot,
    UnsupportedFormatVersion(u16),
    UnsupportedSchemaVersion(u16),
    ConflictingGeneration,
    GenerationExhausted,
    StoreBusy,
    TempCleanupFailed(io::Error),
    CommitDurabilityUncertain {
        generation: u64,
        slot: SnapshotSlot,
        source: io::Error,
    },
}

impl Display for SnapshotStoreError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidLimits(error) => write!(f, "invalid snapshot limits: {error}"),
            Self::Snapshot(error) => Display::fmt(error, f),
            Self::Io { operation, source } => write!(f, "{operation}: {source}"),
            Self::NoValidSnapshot => {
                f.write_str("snapshot store contains no valid supported generation")
            }
            Self::UnsupportedFormatVersion(version) => {
                write!(
                    f,
                    "snapshot store contains unsupported format version {version}"
                )
            }
            Self::UnsupportedSchemaVersion(version) => {
                write!(
                    f,
                    "snapshot store contains unsupported schema version {version}"
                )
            }
            Self::ConflictingGeneration => {
                f.write_str("snapshot slots contain conflicting bytes for the same generation")
            }
            Self::GenerationExhausted => f.write_str("snapshot generation counter is exhausted"),
            Self::StoreBusy => f.write_str("snapshot store is busy"),
            Self::TempCleanupFailed(error) => {
                write!(f, "stale snapshot temp-file cleanup failed: {error}")
            }
            Self::CommitDurabilityUncertain {
                generation,
                slot,
                source,
            } => write!(
                f,
                "generation {generation} was published to slot {slot}, but durability confirmation failed: {source}"
            ),
        }
    }
}

impl Error for SnapshotStoreError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidLimits(error) | Self::Snapshot(error) => Some(error),
            Self::Io { source, .. }
            | Self::TempCleanupFailed(source)
            | Self::CommitDurabilityUncertain { source, .. } => Some(source),
            _ => None,
        }
    }
}

impl From<SnapshotError> for SnapshotStoreError {
    fn from(value: SnapshotError) -> Self {
        Self::Snapshot(value)
    }
}

#[derive(Debug, Clone)]
pub struct SnapshotStore {
    directory: PathBuf,
    limits: SnapshotLimits,
    max_envelope_bytes: usize,
}

impl SnapshotStore {
    /// Open an existing, application-controlled local directory.
    ///
    /// The directory must already exist and be durably established. This method
    /// validates all limits before inspecting the path and never creates it.
    pub fn open(
        directory: impl AsRef<Path>,
        limits: SnapshotLimits,
    ) -> Result<Self, SnapshotStoreError> {
        limits
            .validate()
            .map_err(SnapshotStoreError::InvalidLimits)?;
        let max_envelope_bytes = limits
            .max_payload_bytes
            .checked_add(ENVELOPE_OVERHEAD)
            .ok_or(SnapshotStoreError::InvalidLimits(
                SnapshotError::ResourceLimitExceeded("configured envelope limit"),
            ))?;
        let directory = fs::canonicalize(directory).map_err(|source| SnapshotStoreError::Io {
            operation: "canonicalize snapshot directory",
            source,
        })?;
        let metadata = fs::metadata(&directory).map_err(|source| SnapshotStoreError::Io {
            operation: "inspect snapshot directory",
            source,
        })?;
        if !metadata.is_dir() {
            return Err(SnapshotStoreError::Io {
                operation: "open snapshot directory",
                source: io::Error::new(io::ErrorKind::InvalidInput, "path is not a directory"),
            });
        }
        Ok(Self {
            directory,
            limits,
            max_envelope_bytes,
        })
    }

    /// Load the newest valid supported generation under a shared OS file lock.
    pub fn load(&self) -> Result<Option<LoadedSnapshot>, SnapshotStoreError> {
        let _lock = self.acquire_lock(false)?;
        let (mut a, mut b) = self.inspect_slots()?;
        let (slot, envelope_sha256, rejected_slot, rejection_reason) = {
            let Some((active, recovery)) = select_active(&a, &b)? else {
                return Ok(None);
            };
            (
                active.slot,
                sha256(&active.bytes),
                recovery.as_ref().map(|(rejected, _)| *rejected),
                recovery.map(|(_, reason)| reason),
            )
        };
        let network = match slot {
            SnapshotSlot::A => match &mut a {
                SlotState::Valid(valid) => valid.network.take(),
                _ => None,
            },
            SnapshotSlot::B => match &mut b {
                SlotState::Valid(valid) => valid.network.take(),
                _ => None,
            },
        }
        .ok_or(SnapshotStoreError::NoValidSnapshot)?;
        Ok(Some(LoadedSnapshot {
            network,
            slot,
            envelope_sha256,
            recovery: RecoveryReport {
                selected_slot: Some(slot),
                rejected_slot,
                rejection_reason,
            },
        }))
    }

    /// Durably migrate the newest supported snapshot to the current schema.
    /// The source generation remains untouched in the other slot.
    pub fn migrate_to_current(&self) -> Result<Option<MigrationCommitReport>, SnapshotStoreError> {
        let _lock = self.acquire_lock(true)?;
        self.cleanup_stale_temps()?;
        let (a, b) = self.inspect_slots()?;
        let Some((active, _)) = select_active(&a, &b)? else {
            return Ok(None);
        };
        let source_bytes = active.bytes.clone();
        let source_generation = active.generation;
        let source_slot = active.slot;
        let migrated = SnapshotCodec::migrate_to_current(&source_bytes, self.limits)?;
        if migrated.report.applied_migrations.is_empty() {
            return Ok(None);
        }
        let generation = source_generation
            .checked_add(1)
            .ok_or(SnapshotStoreError::GenerationExhausted)?;
        let target = source_slot.other();
        let mut bytes = migrated.bytes;
        bytes[14..22].copy_from_slice(&generation.to_le_bytes());
        #[cfg(test)]
        if test_failpoint_enabled("invalid_migration_output") {
            // Keep the v3 payload but relabel the envelope as v1 so strict
            // target validation rejects it before any temporary file is created.
            bytes[12..14].copy_from_slice(&1_u16.to_le_bytes());
        }
        SnapshotCodec::decode_with_limits(&bytes, self.limits)?;
        let source_envelope_sha256 = sha256(&source_bytes);
        let committed_envelope_sha256 = sha256(&bytes);

        test_failpoint("before_temp_create").map_err(|source| SnapshotStoreError::Io {
            operation: "create same-directory migrated snapshot temporary file",
            source,
        })?;
        let mut temporary = Builder::new()
            .prefix(TEMP_PREFIX)
            .suffix(TEMP_SUFFIX)
            .tempfile_in(&self.directory)
            .map_err(|source| SnapshotStoreError::Io {
                operation: "create same-directory migrated snapshot temporary file",
                source,
            })?;
        test_failpoint("after_temp_create").map_err(|source| SnapshotStoreError::Io {
            operation: "create same-directory migrated snapshot temporary file",
            source,
        })?;
        test_failpoint("before_write").map_err(|source| SnapshotStoreError::Io {
            operation: "write migrated snapshot temporary file",
            source,
        })?;
        #[cfg(test)]
        if test_failpoint_enabled("after_partial_write") {
            let partial_len = bytes.len() / 2;
            temporary
                .write_all(&bytes[..partial_len])
                .map_err(|source| SnapshotStoreError::Io {
                    operation: "write migrated snapshot temporary file",
                    source,
                })?;
            test_failpoint("after_partial_write").map_err(|source| SnapshotStoreError::Io {
                operation: "write migrated snapshot temporary file",
                source,
            })?;
        }
        temporary
            .write_all(&bytes)
            .map_err(|source| SnapshotStoreError::Io {
                operation: "write migrated snapshot temporary file",
                source,
            })?;
        test_failpoint("before_file_sync").map_err(|source| SnapshotStoreError::Io {
            operation: "sync migrated snapshot temporary file",
            source,
        })?;
        temporary
            .as_file()
            .sync_all()
            .map_err(|source| SnapshotStoreError::Io {
                operation: "sync migrated snapshot temporary file",
                source,
            })?;
        test_failpoint("after_file_sync").map_err(|source| SnapshotStoreError::Io {
            operation: "sync migrated snapshot temporary file",
            source,
        })?;
        let temporary_path = temporary.into_temp_path();
        let destination = self.slot_path(target);
        test_failpoint("before_replace").map_err(|source| SnapshotStoreError::Io {
            operation: "atomically replace inactive snapshot slot with migrated snapshot",
            source,
        })?;
        let durability = match replace_slot(&temporary_path, &destination) {
            Ok(durability) => durability,
            Err(ReplaceFailure::BeforePublish(source)) => {
                return Err(SnapshotStoreError::Io {
                    operation: "atomically replace inactive snapshot slot with migrated snapshot",
                    source,
                });
            }
            #[cfg(target_os = "linux")]
            Err(ReplaceFailure::AfterPublish(source)) => {
                return Err(SnapshotStoreError::CommitDurabilityUncertain {
                    generation,
                    slot: target,
                    source,
                });
            }
        };
        Ok(Some(MigrationCommitReport {
            source_generation,
            committed_generation: generation,
            source_slot,
            committed_slot: target,
            source_envelope_sha256,
            committed_envelope_sha256,
            migration: migrated.report,
            durability,
        }))
    }

    /// Commit a new generation without modifying the currently active slot.
    pub fn save(
        &self,
        config: &crate::domain::CoreConfig,
        graph: &crate::graph::SparseGraph,
        lif_neurons: &std::collections::BTreeMap<crate::domain::NeuronId, crate::neuron::LifNeuron>,
    ) -> Result<CommitReport, SnapshotStoreError> {
        self.save_internal(config, graph, lif_neurons, None)
    }

    /// Atomically persist the graph, neuron models and plasticity coordinator in one v3 payload.
    pub fn save_with_plasticity(
        &self,
        config: &crate::domain::CoreConfig,
        graph: &crate::graph::SparseGraph,
        lif_neurons: &std::collections::BTreeMap<crate::domain::NeuronId, crate::neuron::LifNeuron>,
        plasticity: &crate::plasticity::PlasticityCoordinator,
    ) -> Result<CommitReport, SnapshotStoreError> {
        self.save_internal(config, graph, lif_neurons, Some(plasticity))
    }

    fn save_internal(
        &self,
        config: &crate::domain::CoreConfig,
        graph: &crate::graph::SparseGraph,
        lif_neurons: &std::collections::BTreeMap<crate::domain::NeuronId, crate::neuron::LifNeuron>,
        plasticity: Option<&crate::plasticity::PlasticityCoordinator>,
    ) -> Result<CommitReport, SnapshotStoreError> {
        let _lock = self.acquire_lock(true)?;
        self.cleanup_stale_temps()?;
        let (a, b) = self.inspect_slots()?;
        let (generation, target) = match select_active(&a, &b)? {
            Some((active, _)) => (
                active
                    .generation
                    .checked_add(1)
                    .ok_or(SnapshotStoreError::GenerationExhausted)?,
                active.slot.other(),
            ),
            None => (1, SnapshotSlot::A),
        };

        let bytes = SnapshotCodec::encode_current_with_plasticity_and_limits(
            config,
            graph,
            lif_neurons,
            generation,
            plasticity,
            self.limits,
        )?;
        SnapshotCodec::decode_with_limits(&bytes, self.limits)?;
        let envelope_sha256 = sha256(&bytes);

        test_failpoint("before_temp_create").map_err(|source| SnapshotStoreError::Io {
            operation: "create same-directory snapshot temporary file",
            source,
        })?;
        let mut temporary = Builder::new()
            .prefix(TEMP_PREFIX)
            .suffix(TEMP_SUFFIX)
            .tempfile_in(&self.directory)
            .map_err(|source| SnapshotStoreError::Io {
                operation: "create same-directory snapshot temporary file",
                source,
            })?;
        test_failpoint("after_temp_create").map_err(|source| SnapshotStoreError::Io {
            operation: "create same-directory snapshot temporary file",
            source,
        })?;
        test_failpoint("before_write").map_err(|source| SnapshotStoreError::Io {
            operation: "write snapshot temporary file",
            source,
        })?;
        #[cfg(test)]
        if test_failpoint_enabled("after_partial_write") {
            let partial_len = bytes.len() / 2;
            temporary
                .write_all(&bytes[..partial_len])
                .map_err(|source| SnapshotStoreError::Io {
                    operation: "write snapshot temporary file",
                    source,
                })?;
            test_failpoint("after_partial_write").map_err(|source| SnapshotStoreError::Io {
                operation: "write snapshot temporary file",
                source,
            })?;
        }
        temporary
            .write_all(&bytes)
            .map_err(|source| SnapshotStoreError::Io {
                operation: "write snapshot temporary file",
                source,
            })?;
        test_failpoint("before_file_sync").map_err(|source| SnapshotStoreError::Io {
            operation: "sync snapshot temporary file",
            source,
        })?;
        temporary
            .as_file()
            .sync_all()
            .map_err(|source| SnapshotStoreError::Io {
                operation: "sync snapshot temporary file",
                source,
            })?;
        test_failpoint("after_file_sync").map_err(|source| SnapshotStoreError::Io {
            operation: "sync snapshot temporary file",
            source,
        })?;

        // into_temp_path closes the file handle before the platform replacement.
        let temporary_path = temporary.into_temp_path();
        let destination = self.slot_path(target);
        test_failpoint("before_replace").map_err(|source| SnapshotStoreError::Io {
            operation: "atomically replace inactive snapshot slot",
            source,
        })?;
        let durability = match replace_slot(&temporary_path, &destination) {
            Ok(durability) => durability,
            Err(ReplaceFailure::BeforePublish(source)) => {
                return Err(SnapshotStoreError::Io {
                    operation: "atomically replace inactive snapshot slot",
                    source,
                });
            }
            #[cfg(target_os = "linux")]
            Err(ReplaceFailure::AfterPublish(source)) => {
                return Err(SnapshotStoreError::CommitDurabilityUncertain {
                    generation,
                    slot: target,
                    source,
                });
            }
        };

        Ok(CommitReport {
            generation,
            slot: target,
            envelope_sha256,
            durability,
        })
    }

    fn slot_path(&self, slot: SnapshotSlot) -> PathBuf {
        self.directory.join(slot.file_name())
    }

    fn acquire_lock(&self, exclusive: bool) -> Result<SnapshotLock, SnapshotStoreError> {
        let path = self.directory.join(LOCK_NAME);
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)
            .map_err(|source| SnapshotStoreError::Io {
                operation: "open snapshot lock file",
                source,
            })?;
        let result = if exclusive {
            file.try_lock()
        } else {
            file.try_lock_shared()
        };
        match result {
            Ok(()) => Ok(SnapshotLock { file }),
            Err(TryLockError::WouldBlock) => Err(SnapshotStoreError::StoreBusy),
            Err(TryLockError::Error(source)) => Err(SnapshotStoreError::Io {
                operation: "acquire snapshot OS file lock",
                source,
            }),
        }
    }

    fn inspect_slots(&self) -> Result<(SlotState, SlotState), SnapshotStoreError> {
        Ok((
            self.inspect_slot(SnapshotSlot::A)?,
            self.inspect_slot(SnapshotSlot::B)?,
        ))
    }

    fn inspect_slot(&self, slot: SnapshotSlot) -> Result<SlotState, SnapshotStoreError> {
        let path = self.slot_path(slot);
        let metadata = match fs::symlink_metadata(&path) {
            Ok(metadata) => metadata,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(SlotState::Missing),
            Err(source) => {
                return Err(SnapshotStoreError::Io {
                    operation: "inspect snapshot slot without following symlinks",
                    source,
                });
            }
        };
        if metadata.file_type().is_symlink() || !metadata.file_type().is_file() {
            return Ok(SlotState::Invalid(
                "slot is not a regular non-symlink file".to_owned(),
            ));
        }
        if metadata.len() > self.max_envelope_bytes as u64 {
            return Ok(SlotState::Invalid(format!(
                "slot length {} exceeds configured envelope limit {}",
                metadata.len(),
                self.max_envelope_bytes
            )));
        }

        #[cfg(test)]
        if slot == SnapshotSlot::B && test_failpoint_enabled("grow_slot_after_metadata") {
            let mut file = OpenOptions::new()
                .append(true)
                .open(&path)
                .map_err(|source| SnapshotStoreError::Io {
                    operation: "inject bounded-read growth vector",
                    source,
                })?;
            file.write_all(&vec![0_u8; self.max_envelope_bytes])
                .map_err(|source| SnapshotStoreError::Io {
                    operation: "inject bounded-read growth vector",
                    source,
                })?;
        }

        let file = File::open(&path).map_err(|source| SnapshotStoreError::Io {
            operation: "open snapshot slot",
            source,
        })?;
        let read_limit =
            self.max_envelope_bytes
                .checked_add(1)
                .ok_or_else(|| SnapshotStoreError::Io {
                    operation: "calculate bounded snapshot read limit",
                    source: io::Error::new(
                        io::ErrorKind::InvalidInput,
                        "snapshot read limit overflow",
                    ),
                })?;
        let mut bytes = Vec::with_capacity((metadata.len() as usize).min(read_limit));
        file.take(read_limit as u64)
            .read_to_end(&mut bytes)
            .map_err(|source| SnapshotStoreError::Io {
                operation: "read bounded snapshot slot",
                source,
            })?;
        if bytes.len() > self.max_envelope_bytes {
            return Ok(SlotState::Invalid(
                "slot grew beyond configured envelope limit while being read".to_owned(),
            ));
        }

        match SnapshotCodec::decode_with_limits(&bytes, self.limits) {
            Ok(network) => Ok(SlotState::Valid(Box::new(ValidSlot {
                slot,
                bytes,
                generation: network.generation,
                network: Some(network),
            }))),
            Err(SnapshotError::UnsupportedFormatVersion(version)) => {
                Ok(SlotState::UnsupportedFormat(version))
            }
            Err(SnapshotError::UnsupportedSchemaVersion(version)) => {
                Ok(SlotState::UnsupportedSchema(version))
            }
            Err(error) => Ok(SlotState::Invalid(error.to_string())),
        }
    }

    fn cleanup_stale_temps(&self) -> Result<(), SnapshotStoreError> {
        test_failpoint("temp_cleanup").map_err(SnapshotStoreError::TempCleanupFailed)?;
        let entries =
            fs::read_dir(&self.directory).map_err(SnapshotStoreError::TempCleanupFailed)?;
        for entry in entries {
            let entry = entry.map_err(SnapshotStoreError::TempCleanupFailed)?;
            let name = entry.file_name();
            let name = name.to_string_lossy();
            if !name.starts_with(TEMP_PREFIX) || !name.ends_with(TEMP_SUFFIX) {
                continue;
            }
            let path = entry.path();
            let metadata =
                fs::symlink_metadata(&path).map_err(SnapshotStoreError::TempCleanupFailed)?;
            if metadata.file_type().is_file() && !metadata.file_type().is_symlink() {
                fs::remove_file(path).map_err(SnapshotStoreError::TempCleanupFailed)?;
            }
        }
        Ok(())
    }
}

struct SnapshotLock {
    file: File,
}

impl Drop for SnapshotLock {
    fn drop(&mut self) {
        // Explicitly release the OS lock even if another duplicated/inherited
        // descriptor still refers to this open file description.
        let _ = self.file.unlock();
    }
}

#[derive(Debug)]
struct ValidSlot {
    slot: SnapshotSlot,
    bytes: Vec<u8>,
    generation: u64,
    network: Option<RestoredNetwork>,
}

#[derive(Debug)]
enum SlotState {
    Missing,
    Invalid(String),
    UnsupportedFormat(u16),
    UnsupportedSchema(u16),
    Valid(Box<ValidSlot>),
}

type ActiveSelection<'a> = Option<(&'a ValidSlot, Option<(SnapshotSlot, String)>)>;

fn select_active<'a>(
    a: &'a SlotState,
    b: &'a SlotState,
) -> Result<ActiveSelection<'a>, SnapshotStoreError> {
    for state in [a, b] {
        match state {
            SlotState::UnsupportedFormat(version) => {
                return Err(SnapshotStoreError::UnsupportedFormatVersion(*version));
            }
            SlotState::UnsupportedSchema(version) => {
                return Err(SnapshotStoreError::UnsupportedSchemaVersion(*version));
            }
            _ => {}
        }
    }

    let valid_a = match a {
        SlotState::Valid(valid) => Some(valid.as_ref()),
        _ => None,
    };
    let valid_b = match b {
        SlotState::Valid(valid) => Some(valid.as_ref()),
        _ => None,
    };
    match (valid_a, valid_b) {
        (None, None) if matches!(a, SlotState::Missing) && matches!(b, SlotState::Missing) => {
            Ok(None)
        }
        (None, None) => Err(SnapshotStoreError::NoValidSnapshot),
        (Some(active), None) => Ok(Some((
            active,
            invalid_reason(b).map(|reason| (SnapshotSlot::B, reason)),
        ))),
        (None, Some(active)) => Ok(Some((
            active,
            invalid_reason(a).map(|reason| (SnapshotSlot::A, reason)),
        ))),
        (Some(left), Some(right)) if left.generation > right.generation => Ok(Some((left, None))),
        (Some(left), Some(right)) if right.generation > left.generation => Ok(Some((right, None))),
        (Some(left), Some(right)) if left.bytes == right.bytes => Ok(Some((left, None))),
        (Some(_), Some(_)) => Err(SnapshotStoreError::ConflictingGeneration),
    }
}

fn invalid_reason(state: &SlotState) -> Option<String> {
    match state {
        SlotState::Invalid(reason) => Some(reason.clone()),
        _ => None,
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

enum ReplaceFailure {
    BeforePublish(io::Error),
    #[cfg(target_os = "linux")]
    AfterPublish(io::Error),
}

#[cfg(target_os = "linux")]
fn replace_slot(
    temporary: &Path,
    destination: &Path,
) -> Result<DurabilityConfirmation, ReplaceFailure> {
    #[cfg(test)]
    test_failpoint("replace_operation").map_err(ReplaceFailure::BeforePublish)?;
    fs::rename(temporary, destination).map_err(ReplaceFailure::BeforePublish)?;
    test_failpoint("after_replace_before_directory_sync").map_err(ReplaceFailure::AfterPublish)?;
    let parent = destination.parent().ok_or_else(|| {
        ReplaceFailure::AfterPublish(io::Error::new(
            io::ErrorKind::InvalidInput,
            "slot path has no parent directory",
        ))
    })?;
    File::open(parent)
        .and_then(|directory| directory.sync_all())
        .map_err(ReplaceFailure::AfterPublish)?;
    Ok(DurabilityConfirmation::LinuxFileAndParentDirectorySync)
}

#[cfg(windows)]
#[allow(unsafe_code)]
fn replace_slot(
    temporary: &Path,
    destination: &Path,
) -> Result<DurabilityConfirmation, ReplaceFailure> {
    use std::iter::once;
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::{
        MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
    };

    test_failpoint("windows_movefileex").map_err(ReplaceFailure::BeforePublish)?;
    #[cfg(test)]
    test_failpoint("replace_operation").map_err(ReplaceFailure::BeforePublish)?;
    let source_wide: Vec<u16> = temporary.as_os_str().encode_wide().chain(once(0)).collect();
    let destination_wide: Vec<u16> = destination
        .as_os_str()
        .encode_wide()
        .chain(once(0))
        .collect();
    // SAFETY: both vectors are NUL-terminated UTF-16 buffers that remain alive and
    // immutable for the complete synchronous call. The pointers reference valid
    // readable memory, the API does not retain them, and only the documented
    // replace-existing/write-through flags are supplied.
    let succeeded = unsafe {
        MoveFileExW(
            source_wide.as_ptr(),
            destination_wide.as_ptr(),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
    };
    if succeeded == 0 {
        // Capture the thread's last OS error immediately after the failed call.
        return Err(ReplaceFailure::BeforePublish(io::Error::last_os_error()));
    }
    Ok(DurabilityConfirmation::WindowsMoveFileExWriteThrough)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn replace_slot(
    _temporary: &Path,
    _destination: &Path,
) -> Result<DurabilityConfirmation, ReplaceFailure> {
    Err(ReplaceFailure::BeforePublish(io::Error::new(
        io::ErrorKind::Unsupported,
        "M05-002 durability is supported only on Linux and Windows",
    )))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::Path;
    use std::process::{Command, ExitStatus};

    use crate::domain::CoreConfig;
    use crate::graph::SparseGraph;
    use crate::neuron::LifNeuron;
    use crate::plasticity::{
        HebbianConfig, HebbianEngine, HomeostasisConfig, HomeostasisEngine, LearningEventLog,
        PlasticityCoordinator, PlasticityMode, StdpConfig, StdpEngine,
    };
    use crate::{LifParameters, SimStep, SynapsePolarity};

    use super::*;

    fn fixture() -> (
        CoreConfig,
        SparseGraph,
        BTreeMap<crate::domain::NeuronId, LifNeuron>,
    ) {
        let config = CoreConfig::new("m05-002-failpoint-test").unwrap();
        let mut graph = SparseGraph::new();
        let first = graph.add_neuron().unwrap();
        let second = graph.add_neuron().unwrap();
        graph
            .add_synapse(first, second, SynapsePolarity::Excitatory, 0.5, 2)
            .unwrap();
        let parameters = LifParameters {
            dt_ms: 1.0,
            tau_m_ms: 10.0,
            resting_potential_mv: -65.0,
            reset_potential_mv: -65.0,
            threshold_potential_mv: -50.0,
            membrane_resistance_mohm: 100.0,
            refractory_period_ms: 2.0,
        };
        let models = BTreeMap::from([
            (first, LifNeuron::new(parameters, -65.0, 0.0).unwrap()),
            (second, LifNeuron::new(parameters, -64.0, 1.0).unwrap()),
        ]);
        (config, graph, models)
    }

    fn open_store(path: &Path) -> SnapshotStore {
        SnapshotStore::open(path, SnapshotLimits::default()).unwrap()
    }

    fn spawn_failpoint_child(directory: &Path, failpoint: &str, crash: bool) -> ExitStatus {
        let executable = std::env::current_exe().unwrap();
        let mut command = Command::new(executable);
        command
            .args([
                "--exact",
                "persistence::store::tests::crash_child_entry",
                "--nocapture",
            ])
            .env("NEURALCORE_M05_CHILD_DIR", directory)
            .env("NEURALCORE_M05_TEST_FAILPOINT", failpoint);
        if crash {
            command.env("NEURALCORE_M05_TEST_CRASH", "1");
        } else {
            command.env_remove("NEURALCORE_M05_TEST_CRASH");
        }
        command.status().unwrap()
    }

    fn spawn_migration_failpoint_child(
        directory: &Path,
        failpoint: &str,
        crash: bool,
    ) -> ExitStatus {
        let executable = std::env::current_exe().unwrap();
        let mut command = Command::new(executable);
        command
            .args([
                "--exact",
                "persistence::store::tests::crash_child_entry",
                "--nocapture",
            ])
            .env("NEURALCORE_M05_CHILD_DIR", directory)
            .env("NEURALCORE_M05_CHILD_ACTION", "migrate")
            .env("NEURALCORE_M05_TEST_FAILPOINT", failpoint);
        if crash {
            command.env("NEURALCORE_M05_TEST_CRASH", "1");
        } else {
            command.env_remove("NEURALCORE_M05_TEST_CRASH");
        }
        command.status().unwrap()
    }

    #[test]
    fn crash_child_entry() {
        let Some(directory) = std::env::var_os("NEURALCORE_M05_CHILD_DIR") else {
            return;
        };
        let limits = std::env::var("NEURALCORE_M05_TEST_MAX_PAYLOAD")
            .ok()
            .and_then(|value| value.parse().ok())
            .map_or_else(SnapshotLimits::default, |max_payload_bytes| {
                SnapshotLimits {
                    max_payload_bytes,
                    ..SnapshotLimits::default()
                }
            });
        let store = SnapshotStore::open(Path::new(&directory), limits).unwrap();
        let action =
            std::env::var("NEURALCORE_M05_CHILD_ACTION").unwrap_or_else(|_| "save".to_owned());
        if action == "migrate" {
            let result = store.migrate_to_current();
            assert!(
                result.is_err(),
                "the child failpoint did not interrupt SnapshotStore::migrate_to_current"
            );
            return;
        }
        if action == "load" {
            let loaded = store.load().unwrap().unwrap();
            assert_eq!(loaded.network.generation, 1);
            assert_eq!(loaded.recovery.rejected_slot, Some(SnapshotSlot::B));
            return;
        }
        let (config, graph, models) = fixture();
        let result = store.save(&config, &graph, &models);
        assert!(
            result.is_err(),
            "the child failpoint did not interrupt SnapshotStore::save"
        );
    }

    #[test]
    fn returned_failpoints_preserve_the_previous_generation() {
        let failpoints = [
            "before_temp_create",
            "after_temp_create",
            "before_write",
            "after_partial_write",
            "before_file_sync",
            "after_file_sync",
            "before_replace",
            "temp_cleanup",
        ];
        for failpoint in failpoints {
            let directory = tempfile::tempdir().unwrap();
            let store = open_store(directory.path());
            let (config, graph, models) = fixture();
            store.save(&config, &graph, &models).unwrap();
            if failpoint == "temp_cleanup" {
                std::fs::write(
                    directory.path().join(".neuralcore-snapshot-stale.tmp"),
                    b"stale",
                )
                .unwrap();
            }

            let status = spawn_failpoint_child(directory.path(), failpoint, false);
            assert!(
                status.success(),
                "failpoint {failpoint} child failed: {status}"
            );
            let loaded = store.load().unwrap().unwrap();
            assert_eq!(loaded.network.generation, 1, "failpoint {failpoint}");
            assert_eq!(loaded.slot, SnapshotSlot::A, "failpoint {failpoint}");
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn post_replace_sync_error_is_an_uncertain_commit_and_keeps_old_slot() {
        let directory = tempfile::tempdir().unwrap();
        let store = open_store(directory.path());
        let (config, graph, models) = fixture();
        store.save(&config, &graph, &models).unwrap();

        let status = spawn_failpoint_child(
            directory.path(),
            "after_replace_before_directory_sync",
            false,
        );
        assert!(status.success());
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 2);
        assert_eq!(loaded.slot, SnapshotSlot::B);

        let older =
            SnapshotCodec::decode(&std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap())
                .unwrap();
        assert_eq!(older.generation, 1);
    }

    #[test]
    fn subprocess_termination_releases_lock_and_preserves_complete_generations() {
        let cases = [
            ("before_temp_create", 1_u64),
            ("after_temp_create", 1_u64),
            ("after_partial_write", 1_u64),
            ("after_file_sync", 1_u64),
            #[cfg(target_os = "linux")]
            ("after_replace_before_directory_sync", 2_u64),
        ];

        for (failpoint, expected_generation) in cases {
            let directory = tempfile::tempdir().unwrap();
            let store = open_store(directory.path());
            let (config, graph, models) = fixture();
            store.save(&config, &graph, &models).unwrap();

            let status = spawn_failpoint_child(directory.path(), failpoint, true);
            assert_eq!(
                status.code(),
                Some(86),
                "child did not terminate at failpoint {failpoint}: {status}"
            );
            let loaded = store
                .load()
                .unwrap_or_else(|error| {
                    panic!("load after child failpoint {failpoint} failed: {error}")
                })
                .unwrap();
            assert_eq!(
                loaded.network.generation, expected_generation,
                "failpoint {failpoint}"
            );
            let next = store.save(&config, &graph, &models).unwrap();
            assert_eq!(next.generation, expected_generation + 1);
        }
    }

    #[test]
    fn initial_save_process_crash_before_replace_leaves_empty_retryable_store() {
        let directory = tempfile::tempdir().unwrap();
        let store = open_store(directory.path());
        let status = spawn_failpoint_child(directory.path(), "before_replace", true);
        assert_eq!(status.code(), Some(86));
        assert!(store.load().unwrap().is_none());

        let (config, graph, models) = fixture();
        let commit = store.save(&config, &graph, &models).unwrap();
        assert_eq!(commit.generation, 1);
        assert_eq!(commit.slot, SnapshotSlot::A);
    }

    #[cfg(windows)]
    #[test]
    fn windows_movefileex_failure_preserves_the_previous_generation() {
        let directory = tempfile::tempdir().unwrap();
        let store = open_store(directory.path());
        let (config, graph, models) = fixture();
        store.save(&config, &graph, &models).unwrap();

        let status = spawn_failpoint_child(directory.path(), "windows_movefileex", false);
        assert!(status.success());
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 1);
        assert_eq!(loaded.slot, SnapshotSlot::A);
    }

    #[test]
    fn bounded_reader_rejects_a_slot_that_grows_after_metadata_inspection() {
        let directory = tempfile::tempdir().unwrap();
        let limits = SnapshotLimits {
            max_payload_bytes: 4096,
            ..SnapshotLimits::default()
        };
        let store = SnapshotStore::open(directory.path(), limits).unwrap();
        let (config, graph, models) = fixture();
        store.save(&config, &graph, &models).unwrap();
        store.save(&config, &graph, &models).unwrap();

        let executable = std::env::current_exe().unwrap();
        let status = Command::new(executable)
            .args([
                "--exact",
                "persistence::store::tests::crash_child_entry",
                "--nocapture",
            ])
            .env("NEURALCORE_M05_CHILD_DIR", directory.path())
            .env("NEURALCORE_M05_CHILD_ACTION", "load")
            .env("NEURALCORE_M05_TEST_FAILPOINT", "grow_slot_after_metadata")
            .env("NEURALCORE_M05_TEST_MAX_PAYLOAD", "4096")
            .status()
            .unwrap();
        assert!(status.success());
        assert!(
            std::fs::metadata(directory.path().join("snapshot.b.ncs"))
                .unwrap()
                .len()
                > (4096 + 64) as u64
        );
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn initial_save_process_crash_after_replace_leaves_complete_generation_one() {
        let directory = tempfile::tempdir().unwrap();
        let store = open_store(directory.path());
        let status = spawn_failpoint_child(
            directory.path(),
            "after_replace_before_directory_sync",
            true,
        );
        assert_eq!(status.code(), Some(86));
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 1);
        assert_eq!(loaded.slot, SnapshotSlot::A);
    }
    #[test]
    fn new_store_saves_schema_v3_snapshots() {
        let directory = tempfile::tempdir().unwrap();
        let store = open_store(directory.path());
        let (config, graph, models) = fixture();

        let commit = store.save(&config, &graph, &models).unwrap();
        let path = directory.path().join("snapshot.a.ncs");
        let bytes = std::fs::read(path).unwrap();

        assert_eq!(commit.generation, 1);
        assert_eq!(u16::from_le_bytes([bytes[12], bytes[13]]), 3);
        assert_eq!(store.load().unwrap().unwrap().network.generation, 1);
    }

    #[test]
    fn store_migrates_v1_to_v3_and_preserves_the_source_slot() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let source = SnapshotCodec::encode_with_limits(
            &config,
            &graph,
            &models,
            7,
            SnapshotLimits::default(),
        )
        .unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
        let store = open_store(directory.path());

        let report = store.migrate_to_current().unwrap().unwrap();
        assert_eq!(report.source_generation, 7);
        assert_eq!(report.committed_generation, 8);
        assert_eq!(report.source_slot, SnapshotSlot::A);
        assert_eq!(report.committed_slot, SnapshotSlot::B);
        assert_eq!(report.migration.source_schema, 1);
        assert_eq!(report.migration.target_schema, 3);
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            source
        );
        let migrated = std::fs::read(directory.path().join("snapshot.b.ncs")).unwrap();
        assert_eq!(u16::from_le_bytes([migrated[12], migrated[13]]), 3);
        assert_eq!(u64::from_le_bytes(migrated[14..22].try_into().unwrap()), 8);
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 8);
        assert_eq!(loaded.slot, SnapshotSlot::B);
        assert!(store.migrate_to_current().unwrap().is_none());
    }

    #[test]
    fn store_saves_and_loads_plasticity_state_in_schema_v3_payload() {
        let directory = tempfile::tempdir().unwrap();
        let (config, mut graph, models) = fixture();
        let mut neurons = graph.neuron_ids();
        let source = neurons.next().unwrap();
        let target = neurons.next().unwrap();
        let edge = graph.synapse_ids().next().unwrap();
        let mut coordinator = PlasticityCoordinator::new(
            PlasticityMode::Combined,
            &graph,
            Some(
                StdpEngine::new(StdpConfig {
                    a_plus_na: 0.1,
                    a_minus_na: 0.1,
                    tau_pre_steps: 10.0,
                    tau_post_steps: 10.0,
                    w_min_na: 0.0,
                    w_max_na: 2.0,
                })
                .unwrap(),
            ),
            Some(
                HebbianEngine::new(HebbianConfig {
                    eta: 0.1,
                    w_max_na: 2.0,
                })
                .unwrap(),
            ),
            Some(
                HomeostasisEngine::new(HomeostasisConfig::default(), vec![target], &graph)
                    .unwrap(),
            ),
            LearningEventLog::new(16).unwrap(),
        )
        .unwrap();
        let report = coordinator
            .process_step(&mut graph, SimStep::ZERO, &[source, target])
            .unwrap();
        assert_eq!(report.appended_events.len(), 1);
        let store = open_store(directory.path());

        let commit = store
            .save_with_plasticity(&config, &graph, &models, &coordinator)
            .unwrap();
        assert_eq!(commit.generation, 1);
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 1);
        assert_eq!(
            loaded.network.plasticity.unwrap().snapshot(),
            coordinator.snapshot()
        );
        assert_eq!(
            loaded.network.graph.synapse(edge).unwrap().weight_na,
            graph.synapse(edge).unwrap().weight_na
        );
        let bytes = std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap();
        assert_eq!(u16::from_le_bytes([bytes[12], bytes[13]]), 3);
    }

    #[test]
    fn store_migrates_v2_to_v3_and_preserves_the_source_slot() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let source = SnapshotCodec::encode_v2_with_limits(
            &config,
            &graph,
            &models,
            7,
            SnapshotLimits::default(),
        )
        .unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
        let store = open_store(directory.path());

        let report = store.migrate_to_current().unwrap().unwrap();
        assert_eq!(report.source_generation, 7);
        assert_eq!(report.committed_generation, 8);
        assert_eq!(report.migration.source_schema, 2);
        assert_eq!(report.migration.target_schema, 3);
        assert_eq!(report.source_slot, SnapshotSlot::A);
        assert_eq!(report.committed_slot, SnapshotSlot::B);
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            source
        );
        let migrated = std::fs::read(directory.path().join("snapshot.b.ncs")).unwrap();
        assert_eq!(u16::from_le_bytes([migrated[12], migrated[13]]), 3);
        assert_eq!(u64::from_le_bytes(migrated[14..22].try_into().unwrap()), 8);
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 8);
        assert_eq!(loaded.slot, SnapshotSlot::B);
    }

    #[test]
    fn migration_selects_newest_v1_generation_and_preserves_it_in_the_other_slot() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let older = SnapshotCodec::encode(&config, &graph, &models, 6).unwrap();
        let newest = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &older).unwrap();
        std::fs::write(directory.path().join("snapshot.b.ncs"), &newest).unwrap();
        let store = open_store(directory.path());

        let report = store.migrate_to_current().unwrap().unwrap();

        assert_eq!(report.source_generation, 7);
        assert_eq!(report.source_slot, SnapshotSlot::B);
        assert_eq!(report.committed_generation, 8);
        assert_eq!(report.committed_slot, SnapshotSlot::A);
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.b.ncs")).unwrap(),
            newest
        );
        let migrated = std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap();
        assert_eq!(u16::from_le_bytes([migrated[12], migrated[13]]), 3);
        assert_eq!(u64::from_le_bytes(migrated[14..22].try_into().unwrap()), 8);
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 8);
        assert_eq!(loaded.slot, SnapshotSlot::A);
    }

    #[test]
    fn migration_generation_overflow_preserves_both_source_slots() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let older = SnapshotCodec::encode(&config, &graph, &models, u64::MAX - 1).unwrap();
        let newest = SnapshotCodec::encode(&config, &graph, &models, u64::MAX).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &older).unwrap();
        std::fs::write(directory.path().join("snapshot.b.ncs"), &newest).unwrap();
        let store = open_store(directory.path());

        assert!(matches!(
            store.migrate_to_current(),
            Err(SnapshotStoreError::GenerationExhausted)
        ));
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            older
        );
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.b.ncs")).unwrap(),
            newest
        );
    }

    #[test]
    fn migration_rejects_future_schema_without_modifying_source() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let mut source = SnapshotCodec::encode(&config, &graph, &models, 4).unwrap();
        source[12..14].copy_from_slice(&4u16.to_le_bytes());
        std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
        let store = open_store(directory.path());

        assert!(matches!(
            store.migrate_to_current(),
            Err(SnapshotStoreError::UnsupportedSchemaVersion(4))
        ));
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            source
        );
    }
    #[test]
    fn migration_failpoints_before_publish_preserve_exact_v1_source_slot() {
        let failpoints = [
            "before_temp_create",
            "after_temp_create",
            "before_write",
            "after_partial_write",
            "before_file_sync",
            "after_file_sync",
            "before_replace",
            "replace_operation",
            "temp_cleanup",
        ];
        for failpoint in failpoints {
            let directory = tempfile::tempdir().unwrap();
            let (config, graph, models) = fixture();
            let older = SnapshotCodec::encode(&config, &graph, &models, 6).unwrap();
            let source = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
            std::fs::write(directory.path().join("snapshot.a.ncs"), &older).unwrap();
            std::fs::write(directory.path().join("snapshot.b.ncs"), &source).unwrap();
            if failpoint == "temp_cleanup" {
                std::fs::write(
                    directory.path().join(".neuralcore-snapshot-stale.tmp"),
                    b"stale",
                )
                .unwrap();
            }
            let store = open_store(directory.path());

            let status = spawn_migration_failpoint_child(directory.path(), failpoint, false);
            assert!(
                status.success(),
                "migration failpoint {failpoint}: {status}"
            );
            assert_eq!(
                std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
                older,
                "older slot changed at failpoint {failpoint}"
            );
            assert_eq!(
                std::fs::read(directory.path().join("snapshot.b.ncs")).unwrap(),
                source,
                "newest source slot changed at failpoint {failpoint}"
            );
            let loaded = store.load().unwrap().unwrap();
            assert_eq!(loaded.network.generation, 7);
            assert_eq!(loaded.slot, SnapshotSlot::B);
        }
    }

    #[test]
    fn load_of_v1_snapshot_is_read_only() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let source = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
        let store = open_store(directory.path());

        let loaded = store.load().unwrap().unwrap();

        assert_eq!(loaded.network.generation, 7);
        assert_eq!(loaded.slot, SnapshotSlot::A);
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            source
        );
        assert!(!directory.path().join("snapshot.b.ncs").exists());
    }

    #[test]
    fn migration_uses_newest_generation_when_other_slot_is_already_v3() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let newest_v1 = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
        let older_v3 = SnapshotCodec::encode_current(&config, &graph, &models, 6).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &newest_v1).unwrap();
        std::fs::write(directory.path().join("snapshot.b.ncs"), &older_v3).unwrap();
        let store = open_store(directory.path());

        let report = store.migrate_to_current().unwrap().unwrap();

        assert_eq!(report.source_generation, 7);
        assert_eq!(report.committed_generation, 8);
        assert_eq!(report.source_slot, SnapshotSlot::A);
        assert_eq!(report.committed_slot, SnapshotSlot::B);
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            newest_v1
        );
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 8);
        assert_eq!(loaded.slot, SnapshotSlot::B);
    }

    #[test]
    fn migration_noops_when_newest_generation_is_already_v3() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let older_v1 = SnapshotCodec::encode(&config, &graph, &models, 6).unwrap();
        let newest_v3 = SnapshotCodec::encode_current(&config, &graph, &models, 7).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &older_v1).unwrap();
        std::fs::write(directory.path().join("snapshot.b.ncs"), &newest_v3).unwrap();
        let store = open_store(directory.path());

        assert!(store.migrate_to_current().unwrap().is_none());
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            older_v1
        );
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.b.ncs")).unwrap(),
            newest_v3
        );
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 7);
        assert_eq!(loaded.slot, SnapshotSlot::B);
    }

    #[test]
    fn migration_rejects_invalid_output_without_mutating_both_source_slots() {
        let directory = tempfile::tempdir().unwrap();
        let store = open_store(directory.path());
        let (config, graph, models) = fixture();
        let source_a = SnapshotCodec::encode(&config, &graph, &models, 2).unwrap();
        let source_b = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();
        std::fs::write(store.slot_path(SnapshotSlot::A), &source_a).unwrap();
        std::fs::write(store.slot_path(SnapshotSlot::B), &source_b).unwrap();
        let before_a = std::fs::read(store.slot_path(SnapshotSlot::A)).unwrap();
        let before_b = std::fs::read(store.slot_path(SnapshotSlot::B)).unwrap();

        let status =
            spawn_migration_failpoint_child(directory.path(), "invalid_migration_output", false);
        assert!(status.success(), "invalid-output child failed: {status}");
        assert_eq!(
            std::fs::read(store.slot_path(SnapshotSlot::A)).unwrap(),
            before_a
        );
        assert_eq!(
            std::fs::read(store.slot_path(SnapshotSlot::B)).unwrap(),
            before_b
        );
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 2);
        assert_eq!(loaded.slot, SnapshotSlot::A);
    }

    #[test]
    fn migration_returns_store_busy_without_mutating_source() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let source = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
        let store = open_store(directory.path());
        let _held_lock = store.acquire_lock(true).unwrap();

        assert!(matches!(
            store.migrate_to_current(),
            Err(SnapshotStoreError::StoreBusy)
        ));
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            source
        );
        assert!(!directory.path().join("snapshot.b.ncs").exists());
    }

    #[cfg(windows)]
    #[test]
    fn migration_windows_replace_failure_preserves_source_generation() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let source = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
        let store = open_store(directory.path());

        let status = spawn_migration_failpoint_child(directory.path(), "windows_movefileex", false);
        assert!(status.success());
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            source
        );
        assert!(!directory.path().join("snapshot.b.ncs").exists());
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 7);
        assert_eq!(loaded.slot, SnapshotSlot::A);
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn migration_post_replace_directory_sync_error_is_uncertain_and_keeps_source() {
        let directory = tempfile::tempdir().unwrap();
        let (config, graph, models) = fixture();
        let source = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
        std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
        let store = open_store(directory.path());

        let status = spawn_migration_failpoint_child(
            directory.path(),
            "after_replace_before_directory_sync",
            false,
        );
        assert!(status.success());
        assert_eq!(
            std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
            source
        );
        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.network.generation, 8);
        assert_eq!(loaded.slot, SnapshotSlot::B);
    }

    #[test]
    fn migration_process_crash_before_publish_keeps_v1_and_after_publish_keeps_both_generations() {
        for (failpoint, expected_generation, expected_slot) in [
            ("before_temp_create", 7_u64, SnapshotSlot::A),
            ("after_partial_write", 7_u64, SnapshotSlot::A),
            ("after_file_sync", 7_u64, SnapshotSlot::A),
            #[cfg(target_os = "linux")]
            (
                "after_replace_before_directory_sync",
                8_u64,
                SnapshotSlot::B,
            ),
        ] {
            let directory = tempfile::tempdir().unwrap();
            let (config, graph, models) = fixture();
            let source = SnapshotCodec::encode(&config, &graph, &models, 7).unwrap();
            std::fs::write(directory.path().join("snapshot.a.ncs"), &source).unwrap();
            let store = open_store(directory.path());

            let status = spawn_migration_failpoint_child(directory.path(), failpoint, true);
            assert_eq!(status.code(), Some(86), "migration crash at {failpoint}");
            assert_eq!(
                std::fs::read(directory.path().join("snapshot.a.ncs")).unwrap(),
                source
            );
            let loaded = store.load().unwrap().unwrap();
            assert_eq!(loaded.network.generation, expected_generation);
            assert_eq!(loaded.slot, expected_slot);
        }
    }
}
