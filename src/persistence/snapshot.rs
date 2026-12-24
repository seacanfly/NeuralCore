//! Versioned, checksummed in-memory snapshot codec.
//!
//! This module deliberately does not perform filesystem I/O. M05-002 owns
//! atomic storage; M05-001 owns a validated portable snapshot representation.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::io::{self, Write};

use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::contracts::NeuronModel;
use crate::domain::{CoreConfig, LifParameters, NeuronId, NeuronState};
use crate::graph::IdSnapshot;
use crate::graph::{GraphSnapshotError, SparseGraph, SparseGraphSnapshot};
use crate::neuron::LifNeuron;
use crate::plasticity::{
    MAX_LEARNING_EVENT_LOG_CAPACITY, PlasticityCoordinator, PlasticityCoordinatorSnapshot,
};

const MAGIC: [u8; 10] = *b"NCORE\0SNAP";
const FORMAT_VERSION: u16 = 1;
const SCHEMA_VERSION_V1: u16 = 1;
const SCHEMA_VERSION_V2: u16 = 2;
const SCHEMA_VERSION_CURRENT: u16 = 3;
const HEADER_LEN: usize = 10 + 2 + 2 + 8 + 8 + 32;

#[derive(Debug)]
pub enum SnapshotError {
    InvalidMagic,
    UnsupportedFormatVersion(u16),
    UnsupportedSchemaVersion(u16),
    MissingMigrationPath {
        source_schema: u16,
        target_schema: u16,
    },
    InvalidMigrationRegistry(&'static str),
    TruncatedHeader,
    PayloadLengthMismatch,
    TrailingData,
    ChecksumMismatch,
    InvalidGeneration,
    ResourceLimitExceeded(&'static str),
    InvalidPayload(String),
    InvalidCoreConfig,
    InvalidNeuronModel(String),
    InvalidModelReference,
    DuplicateNeuronModel,
    Graph(GraphSnapshotError),
    Neuron(String),
}

impl Display for SnapshotError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidMagic => write!(f, "invalid snapshot magic"),
            Self::UnsupportedFormatVersion(version) => {
                write!(f, "unsupported snapshot format version {version}")
            }
            Self::UnsupportedSchemaVersion(version) => {
                write!(f, "unsupported snapshot schema version {version}")
            }
            Self::MissingMigrationPath {
                source_schema,
                target_schema,
            } => write!(
                f,
                "no snapshot migration path from schema {source_schema} to {target_schema}"
            ),
            Self::InvalidMigrationRegistry(reason) => {
                write!(f, "snapshot migration registry is invalid: {reason}")
            }
            Self::TruncatedHeader => write!(f, "snapshot header is truncated"),
            Self::PayloadLengthMismatch => {
                write!(f, "snapshot payload length does not match header")
            }
            Self::TrailingData => write!(f, "snapshot contains trailing data"),
            Self::ChecksumMismatch => write!(f, "snapshot payload checksum mismatch"),
            Self::InvalidGeneration => write!(f, "snapshot generation must be greater than zero"),
            Self::ResourceLimitExceeded(name) => {
                write!(f, "snapshot resource limit exceeded: {name}")
            }
            Self::InvalidPayload(reason) => write!(f, "snapshot payload is invalid: {reason}"),
            Self::InvalidCoreConfig => write!(f, "snapshot core configuration is invalid"),
            Self::InvalidNeuronModel(reason) => {
                write!(f, "snapshot neuron model is invalid: {reason}")
            }
            Self::InvalidModelReference => {
                write!(f, "snapshot neuron model references a missing graph neuron")
            }
            Self::DuplicateNeuronModel => {
                write!(f, "snapshot contains duplicate neuron model state")
            }
            Self::Graph(error) => Display::fmt(error, f),
            Self::Neuron(reason) => write!(f, "snapshot LIF state is invalid: {reason}"),
        }
    }
}

impl Error for SnapshotError {}

impl From<GraphSnapshotError> for SnapshotError {
    fn from(value: GraphSnapshotError) -> Self {
        Self::Graph(value)
    }
}

// These documented defaults are also hard safety ceilings. Callers may lower
// limits for a constrained environment, but cannot opt into unbounded allocations.
const MAX_SNAPSHOT_PAYLOAD_BYTES: usize = 512 * 1024 * 1024;
const MAX_SNAPSHOT_NEURONS: usize = 10_000_000;
const MAX_SNAPSHOT_SYNAPSES: usize = 100_000_000;
const MAX_SNAPSHOT_PENDING_EVENTS: usize = 100_000_000;
const MAX_SNAPSHOT_LIF_MODELS: usize = 10_000_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotLimits {
    pub max_payload_bytes: usize,
    pub max_neurons: usize,
    pub max_synapses: usize,
    pub max_pending_events: usize,
    pub max_lif_models: usize,
}

impl Default for SnapshotLimits {
    fn default() -> Self {
        Self {
            max_payload_bytes: MAX_SNAPSHOT_PAYLOAD_BYTES,
            max_neurons: MAX_SNAPSHOT_NEURONS,
            max_synapses: MAX_SNAPSHOT_SYNAPSES,
            max_pending_events: MAX_SNAPSHOT_PENDING_EVENTS,
            max_lif_models: MAX_SNAPSHOT_LIF_MODELS,
        }
    }
}

impl SnapshotLimits {
    pub(crate) fn validate(self) -> Result<(), SnapshotError> {
        if self.max_payload_bytes > MAX_SNAPSHOT_PAYLOAD_BYTES {
            return Err(SnapshotError::ResourceLimitExceeded(
                "configured payload limit",
            ));
        }
        if self.max_neurons > MAX_SNAPSHOT_NEURONS {
            return Err(SnapshotError::ResourceLimitExceeded(
                "configured neuron limit",
            ));
        }
        if self.max_synapses > MAX_SNAPSHOT_SYNAPSES {
            return Err(SnapshotError::ResourceLimitExceeded(
                "configured synapse limit",
            ));
        }
        if self.max_pending_events > MAX_SNAPSHOT_PENDING_EVENTS {
            return Err(SnapshotError::ResourceLimitExceeded(
                "configured pending-event limit",
            ));
        }
        if self.max_lif_models > MAX_SNAPSHOT_LIF_MODELS {
            return Err(SnapshotError::ResourceLimitExceeded(
                "configured LIF-model limit",
            ));
        }
        Ok(())
    }
}

#[derive(Debug)]
pub struct RestoredNetwork {
    pub generation: u64,
    pub config: CoreConfig,
    pub graph: SparseGraph,
    pub lif_neurons: BTreeMap<NeuronId, LifNeuron>,
    pub plasticity: Option<PlasticityCoordinator>,
}

#[derive(Debug, Default, Clone, Copy)]
pub struct SnapshotCodec;

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SnapshotPayloadV1 {
    core_instance_name: String,
    graph: SparseGraphSnapshot,
    lif_neurons: Vec<LifNeuronSnapshot>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LifNeuronSnapshot {
    neuron_id: IdSnapshot,
    model_id: String,
    model_version: String,
    parameters: LifParametersSnapshot,
    state: NeuronStateSnapshot,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LifParametersSnapshot {
    dt_ms: f64,
    tau_m_ms: f64,
    resting_potential_mv: f64,
    reset_potential_mv: f64,
    threshold_potential_mv: f64,
    membrane_resistance_mohm: f64,
    refractory_period_ms: f64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NeuronStateSnapshot {
    membrane_potential_mv: f64,
    simulation_time_ms: f64,
    refractory_until_ms: Option<f64>,
    spike_count: u64,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SnapshotPayloadV2 {
    core_instance_name: String,
    graph: SparseGraphSnapshot,
    neuron_models: Vec<NeuronModelSnapshotV2>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct NeuronModelSnapshotV2 {
    neuron_id: IdSnapshot,
    model_id: String,
    model_version: String,
    model_state: ModelStateV2,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    content = "data",
    rename_all = "snake_case",
    deny_unknown_fields
)]
enum ModelStateV2 {
    Lif(LifModelStateV2),
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct LifModelStateV2 {
    parameters: LifParametersSnapshot,
    state: NeuronStateSnapshot,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SnapshotPayloadV3 {
    core_instance_name: String,
    graph: SparseGraphSnapshot,
    neuron_models: Vec<NeuronModelSnapshotV2>,
    plasticity: Option<PlasticityCoordinatorSnapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct MigrationStep {
    source_schema: u16,
    target_schema: u16,
    id: &'static str,
}

const MAX_MIGRATION_STEPS: usize = 8;
const MIGRATION_STEPS: [MigrationStep; 2] = [
    MigrationStep {
        source_schema: SCHEMA_VERSION_V1,
        target_schema: SCHEMA_VERSION_V2,
        id: "m05-003-v1-to-v2",
    },
    MigrationStep {
        source_schema: SCHEMA_VERSION_V2,
        target_schema: SCHEMA_VERSION_CURRENT,
        id: "m06-003-v2-to-v3",
    },
];

fn validate_migration_registry(steps: &[MigrationStep]) -> Result<(), SnapshotError> {
    let mut sources = Vec::new();
    let mut edges = Vec::new();
    let mut ids = Vec::new();

    for step in steps {
        if step.id.trim().is_empty() {
            return Err(SnapshotError::InvalidMigrationRegistry(
                "migration IDs must be non-empty",
            ));
        }
        if ids.contains(&step.id) {
            return Err(SnapshotError::InvalidMigrationRegistry(
                "migration IDs must be unique",
            ));
        }
        if step.source_schema == 0 || step.source_schema.checked_add(1) != Some(step.target_schema)
        {
            return Err(SnapshotError::InvalidMigrationRegistry(
                "migration edges must advance exactly one schema version",
            ));
        }
        if edges.contains(&(step.source_schema, step.target_schema)) {
            return Err(SnapshotError::InvalidMigrationRegistry(
                "duplicate migration edges are not permitted",
            ));
        }
        if sources.contains(&step.source_schema) {
            return Err(SnapshotError::InvalidMigrationRegistry(
                "ambiguous outgoing migration edges are not permitted",
            ));
        }

        ids.push(step.id);
        edges.push((step.source_schema, step.target_schema));
        sources.push(step.source_schema);
    }

    Ok(())
}

fn resolve_migration_path_from(
    steps: &[MigrationStep],
    source_schema: u16,
    target_schema: u16,
) -> Result<Vec<MigrationStep>, SnapshotError> {
    validate_migration_registry(steps)?;

    if source_schema == target_schema {
        return Ok(Vec::new());
    }
    if source_schema > target_schema {
        return Err(SnapshotError::MissingMigrationPath {
            source_schema,
            target_schema,
        });
    }

    let mut path = Vec::new();
    let mut visited = vec![source_schema];
    let mut current = source_schema;

    while current != target_schema {
        if path.len() >= MAX_MIGRATION_STEPS {
            return Err(SnapshotError::InvalidMigrationRegistry(
                "migration chain exceeds MAX_MIGRATION_STEPS",
            ));
        }

        let step = steps
            .iter()
            .find(|step| step.source_schema == current)
            .copied()
            .ok_or(SnapshotError::MissingMigrationPath {
                source_schema: current,
                target_schema,
            })?;

        if visited.contains(&step.target_schema) {
            return Err(SnapshotError::InvalidMigrationRegistry(
                "migration graph contains a cycle",
            ));
        }

        path.push(step);
        current = step.target_schema;
        visited.push(current);
    }

    Ok(path)
}

fn migration_path(
    source_schema: u16,
    target_schema: u16,
) -> Result<Vec<MigrationStep>, SnapshotError> {
    resolve_migration_path_from(&MIGRATION_STEPS, source_schema, target_schema)
}

fn validate_migration_output(
    bytes: &[u8],
    expected_schema: u16,
    limits: SnapshotLimits,
) -> Result<(), SnapshotError> {
    if bytes.len() < HEADER_LEN {
        return Err(SnapshotError::TruncatedHeader);
    }
    let actual_schema = read_u16(bytes, 12);
    if actual_schema != expected_schema {
        return Err(SnapshotError::InvalidMigrationRegistry(
            "migration output schema does not match its registered edge",
        ));
    }
    let _ = SnapshotCodec::decode_with_limits(bytes, limits)?;
    Ok(())
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationReport {
    pub source_schema: u16,
    pub target_schema: u16,
    pub applied_migrations: Vec<String>,
}

#[derive(Debug)]
pub struct MigratedSnapshot {
    pub bytes: Vec<u8>,
    pub report: MigrationReport,
}

impl SnapshotCodec {
    /// Encode a complete in-memory state into the versioned binary envelope.
    pub fn encode(
        config: &CoreConfig,
        graph: &SparseGraph,
        lif_neurons: &BTreeMap<NeuronId, LifNeuron>,
        generation: u64,
    ) -> Result<Vec<u8>, SnapshotError> {
        Self::encode_with_limits(
            config,
            graph,
            lif_neurons,
            generation,
            SnapshotLimits::default(),
        )
    }

    pub fn encode_with_limits(
        config: &CoreConfig,
        graph: &SparseGraph,
        lif_neurons: &BTreeMap<NeuronId, LifNeuron>,
        generation: u64,
        limits: SnapshotLimits,
    ) -> Result<Vec<u8>, SnapshotError> {
        limits.validate()?;
        if generation == 0 {
            return Err(SnapshotError::InvalidGeneration);
        }
        let (
            neuron_count,
            synapse_count,
            pending_event_count,
            neuron_allocator_slots,
            synapse_allocator_slots,
        ) = graph.snapshot_counts();
        if neuron_count > limits.max_neurons {
            return Err(SnapshotError::ResourceLimitExceeded("neuron count"));
        }
        if synapse_count > limits.max_synapses {
            return Err(SnapshotError::ResourceLimitExceeded("synapse count"));
        }
        if pending_event_count > limits.max_pending_events {
            return Err(SnapshotError::ResourceLimitExceeded("pending event count"));
        }
        // Allocator history can exceed the number of currently live entities
        // after repeated create/delete cycles. Bound it before cloning the
        // allocator vectors into the snapshot DTO.
        if neuron_allocator_slots > limits.max_neurons {
            return Err(SnapshotError::ResourceLimitExceeded(
                "neuron allocator slot count",
            ));
        }
        if synapse_allocator_slots > limits.max_synapses {
            return Err(SnapshotError::ResourceLimitExceeded(
                "synapse allocator slot count",
            ));
        }
        let graph_snapshot = graph.snapshot()?;

        if lif_neurons.len() > limits.max_lif_models {
            return Err(SnapshotError::ResourceLimitExceeded("LIF model count"));
        }

        let mut model_records = Vec::with_capacity(lif_neurons.len());
        for (neuron_id, model) in lif_neurons {
            if graph.query_neuron(*neuron_id).is_err() {
                return Err(SnapshotError::InvalidModelReference);
            }
            let descriptor = model.descriptor();
            if descriptor.model_id != "neuralcore.lif" || descriptor.version != "0.1.0" {
                return Err(SnapshotError::InvalidNeuronModel(
                    "only neuralcore.lif version 0.1.0 is supported by schema v1".to_owned(),
                ));
            }
            let model_state = model.state();
            LifNeuron::from_snapshot_state(model.parameters(), model_state)
                .map_err(|error| SnapshotError::Neuron(error.to_string()))?;
            model_records.push(LifNeuronSnapshot {
                neuron_id: IdSnapshot {
                    slot: neuron_id.slot(),
                    generation: neuron_id.generation(),
                },
                model_id: descriptor.model_id.to_owned(),
                model_version: descriptor.version.to_owned(),
                parameters: LifParametersSnapshot::from(model.parameters()),
                state: NeuronStateSnapshot::from(model_state),
            });
        }

        let payload = SnapshotPayloadV1 {
            core_instance_name: config.instance_name().to_owned(),
            graph: graph_snapshot,
            lif_neurons: model_records,
        };
        let mut payload_writer = BoundedVecWriter::new(limits.max_payload_bytes);
        if let Err(error) = serde_json::to_writer(&mut payload_writer, &payload) {
            if payload_writer.limit_exceeded {
                return Err(SnapshotError::ResourceLimitExceeded("payload bytes"));
            }
            return Err(SnapshotError::InvalidPayload(error.to_string()));
        }
        let payload_bytes = payload_writer.into_inner();
        let payload_len = u64::try_from(payload_bytes.len())
            .map_err(|_| SnapshotError::ResourceLimitExceeded("payload bytes"))?;
        let digest = Sha256::digest(&payload_bytes);

        let mut bytes = Vec::with_capacity(HEADER_LEN + payload_bytes.len());
        bytes.extend_from_slice(&MAGIC);
        bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
        bytes.extend_from_slice(&SCHEMA_VERSION_V1.to_le_bytes());
        bytes.extend_from_slice(&generation.to_le_bytes());
        bytes.extend_from_slice(&payload_len.to_le_bytes());
        bytes.extend_from_slice(&digest);
        bytes.extend_from_slice(&payload_bytes);
        Ok(bytes)
    }

    /// Encode using the current schema version. The legacy encode() method
    /// intentionally remains a schema-v1 writer for byte-compatible callers.
    pub fn encode_current(
        config: &CoreConfig,
        graph: &SparseGraph,
        lif_neurons: &BTreeMap<NeuronId, LifNeuron>,
        generation: u64,
    ) -> Result<Vec<u8>, SnapshotError> {
        Self::encode_current_with_limits(
            config,
            graph,
            lif_neurons,
            generation,
            SnapshotLimits::default(),
        )
    }

    pub fn encode_current_with_limits(
        config: &CoreConfig,
        graph: &SparseGraph,
        lif_neurons: &BTreeMap<NeuronId, LifNeuron>,
        generation: u64,
        limits: SnapshotLimits,
    ) -> Result<Vec<u8>, SnapshotError> {
        Self::encode_current_with_plasticity_and_limits(
            config,
            graph,
            lif_neurons,
            generation,
            None,
            limits,
        )
    }

    pub fn encode_current_with_plasticity(
        config: &CoreConfig,
        graph: &SparseGraph,
        lif_neurons: &BTreeMap<NeuronId, LifNeuron>,
        generation: u64,
        plasticity: Option<&PlasticityCoordinator>,
    ) -> Result<Vec<u8>, SnapshotError> {
        Self::encode_current_with_plasticity_and_limits(
            config,
            graph,
            lif_neurons,
            generation,
            plasticity,
            SnapshotLimits::default(),
        )
    }

    pub fn encode_current_with_plasticity_and_limits(
        config: &CoreConfig,
        graph: &SparseGraph,
        lif_neurons: &BTreeMap<NeuronId, LifNeuron>,
        generation: u64,
        plasticity: Option<&PlasticityCoordinator>,
        limits: SnapshotLimits,
    ) -> Result<Vec<u8>, SnapshotError> {
        limits.validate()?;
        if generation == 0 {
            return Err(SnapshotError::InvalidGeneration);
        }
        let (
            neuron_count,
            synapse_count,
            pending_event_count,
            neuron_allocator_slots,
            synapse_allocator_slots,
        ) = graph.snapshot_counts();
        if neuron_count > limits.max_neurons {
            return Err(SnapshotError::ResourceLimitExceeded("neuron count"));
        }
        if synapse_count > limits.max_synapses {
            return Err(SnapshotError::ResourceLimitExceeded("synapse count"));
        }
        if pending_event_count > limits.max_pending_events {
            return Err(SnapshotError::ResourceLimitExceeded("pending event count"));
        }
        if neuron_allocator_slots > limits.max_neurons {
            return Err(SnapshotError::ResourceLimitExceeded(
                "neuron allocator slot count",
            ));
        }
        if synapse_allocator_slots > limits.max_synapses {
            return Err(SnapshotError::ResourceLimitExceeded(
                "synapse allocator slot count",
            ));
        }
        let graph_snapshot = graph.snapshot()?;
        if lif_neurons.len() > limits.max_lif_models {
            return Err(SnapshotError::ResourceLimitExceeded("neuron model count"));
        }
        let mut model_records = Vec::with_capacity(lif_neurons.len());
        for (neuron_id, model) in lif_neurons {
            if graph.query_neuron(*neuron_id).is_err() {
                return Err(SnapshotError::InvalidModelReference);
            }
            let descriptor = model.descriptor();
            if descriptor.model_id != "neuralcore.lif" || descriptor.version != "0.1.0" {
                return Err(SnapshotError::InvalidNeuronModel(
                    "only neuralcore.lif version 0.1.0 is supported by schema v2".to_owned(),
                ));
            }
            let model_state = model.state();
            LifNeuron::from_snapshot_state(model.parameters(), model_state)
                .map_err(|error| SnapshotError::Neuron(error.to_string()))?;
            model_records.push(NeuronModelSnapshotV2 {
                neuron_id: IdSnapshot {
                    slot: neuron_id.slot(),
                    generation: neuron_id.generation(),
                },
                model_id: descriptor.model_id.to_owned(),
                model_version: descriptor.version.to_owned(),
                model_state: ModelStateV2::Lif(LifModelStateV2 {
                    parameters: LifParametersSnapshot::from(model.parameters()),
                    state: NeuronStateSnapshot::from(model_state),
                }),
            });
        }
        let payload = SnapshotPayloadV3 {
            core_instance_name: config.instance_name().to_owned(),
            graph: graph_snapshot,
            neuron_models: model_records,
            plasticity: plasticity.map(PlasticityCoordinator::snapshot),
        };
        encode_envelope(&payload, generation, SCHEMA_VERSION_CURRENT, limits)
    }

    pub(crate) fn encode_v2_with_limits(
        config: &CoreConfig,
        graph: &SparseGraph,
        lif_neurons: &BTreeMap<NeuronId, LifNeuron>,
        generation: u64,
        limits: SnapshotLimits,
    ) -> Result<Vec<u8>, SnapshotError> {
        limits.validate()?;
        if generation == 0 {
            return Err(SnapshotError::InvalidGeneration);
        }
        let (
            neuron_count,
            synapse_count,
            pending_event_count,
            neuron_allocator_slots,
            synapse_allocator_slots,
        ) = graph.snapshot_counts();
        if neuron_count > limits.max_neurons {
            return Err(SnapshotError::ResourceLimitExceeded("neuron count"));
        }
        if synapse_count > limits.max_synapses {
            return Err(SnapshotError::ResourceLimitExceeded("synapse count"));
        }
        if pending_event_count > limits.max_pending_events {
            return Err(SnapshotError::ResourceLimitExceeded("pending event count"));
        }
        if neuron_allocator_slots > limits.max_neurons {
            return Err(SnapshotError::ResourceLimitExceeded(
                "neuron allocator slot count",
            ));
        }
        if synapse_allocator_slots > limits.max_synapses {
            return Err(SnapshotError::ResourceLimitExceeded(
                "synapse allocator slot count",
            ));
        }
        let graph_snapshot = graph.snapshot()?;
        if lif_neurons.len() > limits.max_lif_models {
            return Err(SnapshotError::ResourceLimitExceeded("neuron model count"));
        }
        let mut model_records = Vec::with_capacity(lif_neurons.len());
        for (neuron_id, model) in lif_neurons {
            if graph.query_neuron(*neuron_id).is_err() {
                return Err(SnapshotError::InvalidModelReference);
            }
            let descriptor = model.descriptor();
            if descriptor.model_id != "neuralcore.lif" || descriptor.version != "0.1.0" {
                return Err(SnapshotError::InvalidNeuronModel(
                    "only neuralcore.lif version 0.1.0 is supported by schema v2".to_owned(),
                ));
            }
            let model_state = model.state();
            LifNeuron::from_snapshot_state(model.parameters(), model_state)
                .map_err(|error| SnapshotError::Neuron(error.to_string()))?;
            model_records.push(NeuronModelSnapshotV2 {
                neuron_id: IdSnapshot {
                    slot: neuron_id.slot(),
                    generation: neuron_id.generation(),
                },
                model_id: descriptor.model_id.to_owned(),
                model_version: descriptor.version.to_owned(),
                model_state: ModelStateV2::Lif(LifModelStateV2 {
                    parameters: LifParametersSnapshot::from(model.parameters()),
                    state: NeuronStateSnapshot::from(model_state),
                }),
            });
        }
        let payload = SnapshotPayloadV2 {
            core_instance_name: config.instance_name().to_owned(),
            graph: graph_snapshot,
            neuron_models: model_records,
        };
        encode_envelope(&payload, generation, SCHEMA_VERSION_V2, limits)
    }

    /// Preserve the historical v1 -> v2 migration edge for compatibility checks.
    /// Current callers should normally use `migrate_to_current`.
    pub(crate) fn migrate_v1_to_v2(
        bytes: &[u8],
        limits: SnapshotLimits,
    ) -> Result<Vec<u8>, SnapshotError> {
        limits.validate()?;
        if bytes.len() < HEADER_LEN {
            return Err(SnapshotError::TruncatedHeader);
        }
        if read_u16(bytes, 12) != SCHEMA_VERSION_V1 {
            return Err(SnapshotError::UnsupportedSchemaVersion(read_u16(bytes, 12)));
        }
        let network = Self::decode_with_limits(bytes, limits)?;
        let migrated = Self::encode_v2_with_limits(
            &network.config,
            &network.graph,
            &network.lif_neurons,
            network.generation,
            limits,
        )?;
        validate_migration_output(&migrated, SCHEMA_VERSION_V2, limits)?;
        Ok(migrated)
    }

    /// Migrate a supported historical envelope to the current schema in memory.
    /// This function performs no filesystem writes.
    pub fn migrate_to_current(
        bytes: &[u8],
        limits: SnapshotLimits,
    ) -> Result<MigratedSnapshot, SnapshotError> {
        limits.validate()?;
        if bytes.len() < HEADER_LEN {
            return Err(SnapshotError::TruncatedHeader);
        }
        let source_schema = read_u16(bytes, 12);
        let _ = Self::decode_with_limits(bytes, limits)?;
        let path = migration_path(source_schema, SCHEMA_VERSION_CURRENT)?;
        if path.is_empty() {
            return Ok(MigratedSnapshot {
                bytes: bytes.to_vec(),
                report: MigrationReport {
                    source_schema,
                    target_schema: SCHEMA_VERSION_CURRENT,
                    applied_migrations: Vec::new(),
                },
            });
        }

        let mut migrated_bytes = bytes.to_vec();
        let mut applied_migrations = Vec::with_capacity(path.len());
        for step in path {
            // Each step consumes the validated output of the previous step;
            // never reuse the original decoded runtime state for a later edge.
            let network = Self::decode_with_limits(&migrated_bytes, limits)?;
            match step.id {
                "m05-003-v1-to-v2" => {
                    migrated_bytes = Self::migrate_v1_to_v2(&migrated_bytes, limits)?;
                }
                "m06-003-v2-to-v3" => {
                    migrated_bytes = Self::encode_current_with_limits(
                        &network.config,
                        &network.graph,
                        &network.lif_neurons,
                        network.generation,
                        limits,
                    )?;
                }
                _ => {
                    return Err(SnapshotError::InvalidMigrationRegistry(
                        "migration edge has no registered implementation",
                    ));
                }
            }

            validate_migration_output(&migrated_bytes, step.target_schema, limits)?;
            applied_migrations.push(step.id.to_owned());
        }

        if read_u16(&migrated_bytes, 12) != SCHEMA_VERSION_CURRENT {
            return Err(SnapshotError::MissingMigrationPath {
                source_schema: read_u16(&migrated_bytes, 12),
                target_schema: SCHEMA_VERSION_CURRENT,
            });
        }

        Ok(MigratedSnapshot {
            bytes: migrated_bytes,
            report: MigrationReport {
                source_schema,
                target_schema: SCHEMA_VERSION_CURRENT,
                applied_migrations,
            },
        })
    }

    /// Decode and validate a snapshot into a new graph/model state.
    pub fn decode(bytes: &[u8]) -> Result<RestoredNetwork, SnapshotError> {
        Self::decode_with_limits(bytes, SnapshotLimits::default())
    }

    pub fn decode_with_limits(
        bytes: &[u8],
        limits: SnapshotLimits,
    ) -> Result<RestoredNetwork, SnapshotError> {
        limits.validate()?;
        if bytes.len() < HEADER_LEN {
            return Err(SnapshotError::TruncatedHeader);
        }
        if bytes[..MAGIC.len()] != MAGIC {
            return Err(SnapshotError::InvalidMagic);
        }

        let format_version = read_u16(bytes, 10);
        if format_version != FORMAT_VERSION {
            return Err(SnapshotError::UnsupportedFormatVersion(format_version));
        }
        let schema_version = read_u16(bytes, 12);
        if schema_version != SCHEMA_VERSION_V1
            && schema_version != SCHEMA_VERSION_V2
            && schema_version != SCHEMA_VERSION_CURRENT
        {
            return Err(SnapshotError::UnsupportedSchemaVersion(schema_version));
        }
        let generation = read_u64(bytes, 14);
        if generation == 0 {
            return Err(SnapshotError::InvalidGeneration);
        }
        let payload_len = read_u64(bytes, 22);
        let payload_len = usize::try_from(payload_len)
            .map_err(|_| SnapshotError::ResourceLimitExceeded("payload bytes"))?;
        if payload_len > limits.max_payload_bytes {
            return Err(SnapshotError::ResourceLimitExceeded("payload bytes"));
        }
        let expected_len = HEADER_LEN
            .checked_add(payload_len)
            .ok_or(SnapshotError::ResourceLimitExceeded("payload bytes"))?;
        if bytes.len() < expected_len {
            return Err(SnapshotError::PayloadLengthMismatch);
        }
        if bytes.len() > expected_len {
            return Err(SnapshotError::TrailingData);
        }

        let expected_digest = &bytes[30..HEADER_LEN];
        let payload_bytes = &bytes[HEADER_LEN..];
        let actual_digest = Sha256::digest(payload_bytes);
        if expected_digest != &actual_digest[..] {
            return Err(SnapshotError::ChecksumMismatch);
        }

        preflight_payload(payload_bytes, limits)?;
        if schema_version == SCHEMA_VERSION_CURRENT {
            let payload: SnapshotPayloadV3 = serde_json::from_slice(payload_bytes)
                .map_err(|error| SnapshotError::InvalidPayload(error.to_string()))?;
            validate_graph_counts(&payload.graph, limits)?;
            if payload.neuron_models.len() > limits.max_lif_models {
                return Err(SnapshotError::ResourceLimitExceeded("neuron model count"));
            }
            let config = CoreConfig::new(payload.core_instance_name)
                .map_err(|_| SnapshotError::InvalidCoreConfig)?;
            let graph = SparseGraph::from_snapshot(payload.graph)?;
            let plasticity_snapshot = payload.plasticity;
            let mut lif_neurons = BTreeMap::new();
            for record in payload.neuron_models {
                if record.model_id != "neuralcore.lif" || record.model_version != "0.1.0" {
                    return Err(SnapshotError::InvalidNeuronModel(
                        "unsupported model descriptor or version".to_owned(),
                    ));
                }
                let neuron_id = NeuronId::new(record.neuron_id.slot, record.neuron_id.generation);
                if graph.query_neuron(neuron_id).is_err() {
                    return Err(SnapshotError::InvalidModelReference);
                }
                let (parameters, state) = match record.model_state {
                    ModelStateV2::Lif(data) => {
                        (data.parameters.into_parameters(), data.state.into_state())
                    }
                };
                let model = LifNeuron::from_snapshot_state(parameters, state)
                    .map_err(|error| SnapshotError::Neuron(error.to_string()))?;
                if lif_neurons.insert(neuron_id, model).is_some() {
                    return Err(SnapshotError::DuplicateNeuronModel);
                }
            }
            let plasticity = plasticity_snapshot
                .map(|snapshot| {
                    PlasticityCoordinator::restore(snapshot, &graph).map_err(|error| {
                        SnapshotError::InvalidPayload(format!(
                            "invalid plasticity snapshot: {error}"
                        ))
                    })
                })
                .transpose()?;
            return Ok(RestoredNetwork {
                generation,
                config,
                graph,
                lif_neurons,
                plasticity,
            });
        }
        if schema_version == SCHEMA_VERSION_V2 {
            let payload: SnapshotPayloadV2 = serde_json::from_slice(payload_bytes)
                .map_err(|error| SnapshotError::InvalidPayload(error.to_string()))?;
            validate_graph_counts(&payload.graph, limits)?;
            if payload.neuron_models.len() > limits.max_lif_models {
                return Err(SnapshotError::ResourceLimitExceeded("neuron model count"));
            }
            let config = CoreConfig::new(payload.core_instance_name)
                .map_err(|_| SnapshotError::InvalidCoreConfig)?;
            let graph = SparseGraph::from_snapshot(payload.graph)?;
            let mut lif_neurons = BTreeMap::new();
            for record in payload.neuron_models {
                if record.model_id != "neuralcore.lif" || record.model_version != "0.1.0" {
                    return Err(SnapshotError::InvalidNeuronModel(
                        "unsupported model descriptor or version".to_owned(),
                    ));
                }
                let neuron_id = NeuronId::new(record.neuron_id.slot, record.neuron_id.generation);
                if graph.query_neuron(neuron_id).is_err() {
                    return Err(SnapshotError::InvalidModelReference);
                }
                let (parameters, state) = match record.model_state {
                    ModelStateV2::Lif(data) => {
                        (data.parameters.into_parameters(), data.state.into_state())
                    }
                };
                let model = LifNeuron::from_snapshot_state(parameters, state)
                    .map_err(|error| SnapshotError::Neuron(error.to_string()))?;
                if lif_neurons.insert(neuron_id, model).is_some() {
                    return Err(SnapshotError::DuplicateNeuronModel);
                }
            }
            return Ok(RestoredNetwork {
                generation,
                config,
                graph,
                lif_neurons,
                plasticity: None,
            });
        }
        let payload: SnapshotPayloadV1 = serde_json::from_slice(payload_bytes)
            .map_err(|error| SnapshotError::InvalidPayload(error.to_string()))?;
        validate_graph_counts(&payload.graph, limits)?;
        if payload.lif_neurons.len() > limits.max_lif_models {
            return Err(SnapshotError::ResourceLimitExceeded("LIF model count"));
        }

        let config = CoreConfig::new(payload.core_instance_name)
            .map_err(|_| SnapshotError::InvalidCoreConfig)?;
        let graph = SparseGraph::from_snapshot(payload.graph)?;
        let mut lif_neurons = BTreeMap::new();
        for record in payload.lif_neurons {
            if record.model_id != "neuralcore.lif" || record.model_version != "0.1.0" {
                return Err(SnapshotError::InvalidNeuronModel(
                    "unsupported model descriptor or version".to_owned(),
                ));
            }
            let neuron_id = NeuronId::new(record.neuron_id.slot, record.neuron_id.generation);
            if graph.query_neuron(neuron_id).is_err() {
                return Err(SnapshotError::InvalidModelReference);
            }
            let parameters = record.parameters.into_parameters();
            let state = record.state.into_state();
            let model = LifNeuron::from_snapshot_state(parameters, state)
                .map_err(|error| SnapshotError::Neuron(error.to_string()))?;
            if lif_neurons.insert(neuron_id, model).is_some() {
                return Err(SnapshotError::DuplicateNeuronModel);
            }
        }

        Ok(RestoredNetwork {
            generation,
            config,
            graph,
            lif_neurons,
            plasticity: None,
        })
    }
}

fn encode_envelope<T: Serialize>(
    payload: &T,
    generation: u64,
    schema_version: u16,
    limits: SnapshotLimits,
) -> Result<Vec<u8>, SnapshotError> {
    let mut payload_writer = BoundedVecWriter::new(limits.max_payload_bytes);
    if let Err(error) = serde_json::to_writer(&mut payload_writer, payload) {
        if payload_writer.limit_exceeded {
            return Err(SnapshotError::ResourceLimitExceeded("payload bytes"));
        }
        return Err(SnapshotError::InvalidPayload(error.to_string()));
    }
    let payload_bytes = payload_writer.into_inner();
    let payload_len = u64::try_from(payload_bytes.len())
        .map_err(|_| SnapshotError::ResourceLimitExceeded("payload bytes"))?;
    let digest = Sha256::digest(&payload_bytes);
    let mut bytes = Vec::with_capacity(HEADER_LEN + payload_bytes.len());
    bytes.extend_from_slice(&MAGIC);
    bytes.extend_from_slice(&FORMAT_VERSION.to_le_bytes());
    bytes.extend_from_slice(&schema_version.to_le_bytes());
    bytes.extend_from_slice(&generation.to_le_bytes());
    bytes.extend_from_slice(&payload_len.to_le_bytes());
    bytes.extend_from_slice(&digest);
    bytes.extend_from_slice(&payload_bytes);
    Ok(bytes)
}

// Preflight array lengths with IgnoredAny before serde allocates the typed DTO
// vectors. The payload byte limit bounds the input itself; this pass enforces
// entity and allocator limits before materializing potentially large arrays.
fn preflight_payload(payload_bytes: &[u8], limits: SnapshotLimits) -> Result<(), SnapshotError> {
    let mut deserializer = serde_json::Deserializer::from_slice(payload_bytes);
    let result = PayloadPreflightSeed { limits }
        .deserialize(&mut deserializer)
        .and_then(|()| deserializer.end());

    if let Err(error) = result {
        let message = error.to_string();
        for resource in [
            "neuron count",
            "synapse count",
            "pending event count",
            "LIF model count",
            "neuron allocator slot count",
            "neuron allocator free-list count",
            "synapse allocator slot count",
            "synapse allocator free-list count",
            "plasticity STDP trace count",
            "plasticity population count",
            "plasticity spike-count entry count",
            "learning event count",
        ] {
            if message.contains(&format!("M05_RESOURCE_LIMIT:{resource}")) {
                return Err(SnapshotError::ResourceLimitExceeded(resource));
            }
        }
        return Err(SnapshotError::InvalidPayload(message));
    }
    Ok(())
}

struct CountSeed {
    limit: usize,
    resource: &'static str,
}

impl<'de> DeserializeSeed<'de> for CountSeed {
    type Value = usize;

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_seq(CountVisitor {
            limit: self.limit,
            resource: self.resource,
        })
    }
}

struct CountVisitor {
    limit: usize,
    resource: &'static str,
}

impl<'de> Visitor<'de> for CountVisitor {
    type Value = usize;

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "an array containing at most {} elements",
            self.limit
        )
    }

    fn visit_seq<A>(self, mut sequence: A) -> Result<Self::Value, A::Error>
    where
        A: SeqAccess<'de>,
    {
        let mut count = 0usize;
        while sequence.next_element::<IgnoredAny>()?.is_some() {
            count = count
                .checked_add(1)
                .ok_or_else(|| de::Error::custom("M05_RESOURCE_LIMIT:array length overflow"))?;
            if count > self.limit {
                return Err(de::Error::custom(format!(
                    "M05_RESOURCE_LIMIT:{}",
                    self.resource
                )));
            }
        }
        Ok(count)
    }
}

struct PayloadPreflightSeed {
    limits: SnapshotLimits,
}

impl<'de> DeserializeSeed<'de> for PayloadPreflightSeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_map(PayloadPreflightVisitor {
            limits: self.limits,
        })
    }
}

struct PayloadPreflightVisitor {
    limits: SnapshotLimits,
}

impl<'de> Visitor<'de> for PayloadPreflightVisitor {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a versioned snapshot payload object")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "graph" => {
                    map.next_value_seed(GraphPreflightSeed {
                        limits: self.limits,
                    })?;
                }
                "lif_neurons" => {
                    map.next_value_seed(CountSeed {
                        limit: self.limits.max_lif_models,
                        resource: "LIF model count",
                    })?;
                }
                "neuron_models" => {
                    map.next_value_seed(CountSeed {
                        limit: self.limits.max_lif_models,
                        resource: "neuron model count",
                    })?;
                }
                "plasticity" => {
                    map.next_value_seed(PlasticityPreflightSeed {
                        limits: self.limits,
                    })?;
                }
                _ => {
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }
        Ok(())
    }
}

struct PlasticityPreflightSeed {
    limits: SnapshotLimits,
}

impl<'de> DeserializeSeed<'de> for PlasticityPreflightSeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(PlasticityPreflightVisitor {
            limits: self.limits,
        })
    }
}

struct PlasticityPreflightVisitor {
    limits: SnapshotLimits,
}

impl<'de> Visitor<'de> for PlasticityPreflightVisitor {
    type Value = ();

    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(())
    }

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a plasticity coordinator snapshot object")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "stdp" => map.next_value_seed(PlasticityArrayPreflightSeed {
                    array_name: "traces",
                    limit: self.limits.max_synapses,
                    resource: "plasticity STDP trace count",
                })?,
                "homeostasis" => map.next_value_seed(HomeostasisPreflightSeed {
                    limits: self.limits,
                })?,
                "event_log" => map.next_value_seed(PlasticityArrayPreflightSeed {
                    array_name: "events",
                    limit: MAX_LEARNING_EVENT_LOG_CAPACITY,
                    resource: "learning event count",
                })?,
                _ => {
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }
        Ok(())
    }
}

struct HomeostasisPreflightSeed {
    limits: SnapshotLimits,
}

impl<'de> DeserializeSeed<'de> for HomeostasisPreflightSeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(HomeostasisPreflightVisitor {
            limits: self.limits,
        })
    }
}

struct HomeostasisPreflightVisitor {
    limits: SnapshotLimits,
}

impl<'de> Visitor<'de> for HomeostasisPreflightVisitor {
    type Value = ();

    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(())
    }

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a homeostasis engine snapshot object")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "population" => {
                    let _ = map.next_value_seed(CountSeed {
                        limit: self.limits.max_neurons,
                        resource: "plasticity population count",
                    })?;
                }
                "spike_counts" => {
                    let _ = map.next_value_seed(CountSeed {
                        limit: self.limits.max_neurons,
                        resource: "plasticity spike-count entry count",
                    })?;
                }
                _ => {
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }
        Ok(())
    }
}

struct PlasticityArrayPreflightSeed {
    array_name: &'static str,
    limit: usize,
    resource: &'static str,
}

impl<'de> DeserializeSeed<'de> for PlasticityArrayPreflightSeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_any(PlasticityArrayPreflightVisitor {
            array_name: self.array_name,
            limit: self.limit,
            resource: self.resource,
        })
    }
}

struct PlasticityArrayPreflightVisitor {
    array_name: &'static str,
    limit: usize,
    resource: &'static str,
}

impl<'de> Visitor<'de> for PlasticityArrayPreflightVisitor {
    type Value = ();

    fn visit_unit<E>(self) -> Result<Self::Value, E>
    where
        E: de::Error,
    {
        Ok(())
    }

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a plasticity engine snapshot object")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while let Some(key) = map.next_key::<String>()? {
            if key == self.array_name {
                map.next_value_seed(CountSeed {
                    limit: self.limit,
                    resource: self.resource,
                })?;
            } else {
                let _: IgnoredAny = map.next_value()?;
            }
        }
        Ok(())
    }
}

struct GraphPreflightSeed {
    limits: SnapshotLimits,
}

impl<'de> DeserializeSeed<'de> for GraphPreflightSeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_map(GraphPreflightVisitor {
            limits: self.limits,
        })
    }
}

struct GraphPreflightVisitor {
    limits: SnapshotLimits,
}

impl<'de> Visitor<'de> for GraphPreflightVisitor {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a sparse graph snapshot object")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "neurons" => {
                    map.next_value_seed(CountSeed {
                        limit: self.limits.max_neurons,
                        resource: "neuron count",
                    })?;
                }
                "synapses" => {
                    map.next_value_seed(CountSeed {
                        limit: self.limits.max_synapses,
                        resource: "synapse count",
                    })?;
                }
                "pending_events" => {
                    map.next_value_seed(CountSeed {
                        limit: self.limits.max_pending_events,
                        resource: "pending event count",
                    })?;
                }
                "neuron_allocator" => {
                    map.next_value_seed(AllocatorPreflightSeed {
                        limit: self.limits.max_neurons,
                        slots_resource: "neuron allocator slot count",
                        free_resource: "neuron allocator free-list count",
                    })?;
                }
                "synapse_allocator" => {
                    map.next_value_seed(AllocatorPreflightSeed {
                        limit: self.limits.max_synapses,
                        slots_resource: "synapse allocator slot count",
                        free_resource: "synapse allocator free-list count",
                    })?;
                }
                _ => {
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }
        Ok(())
    }
}

struct AllocatorPreflightSeed {
    limit: usize,
    slots_resource: &'static str,
    free_resource: &'static str,
}

impl<'de> DeserializeSeed<'de> for AllocatorPreflightSeed {
    type Value = ();

    fn deserialize<D>(self, deserializer: D) -> Result<Self::Value, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        deserializer.deserialize_map(AllocatorPreflightVisitor {
            limit: self.limit,
            slots_resource: self.slots_resource,
            free_resource: self.free_resource,
        })
    }
}

struct AllocatorPreflightVisitor {
    limit: usize,
    slots_resource: &'static str,
    free_resource: &'static str,
}

impl<'de> Visitor<'de> for AllocatorPreflightVisitor {
    type Value = ();

    fn expecting(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("a slot allocator snapshot object")
    }

    fn visit_map<A>(self, mut map: A) -> Result<Self::Value, A::Error>
    where
        A: MapAccess<'de>,
    {
        while let Some(key) = map.next_key::<String>()? {
            match key.as_str() {
                "slots" => {
                    map.next_value_seed(CountSeed {
                        limit: self.limit,
                        resource: self.slots_resource,
                    })?;
                }
                "free" => {
                    map.next_value_seed(CountSeed {
                        limit: self.limit,
                        resource: self.free_resource,
                    })?;
                }
                _ => {
                    let _: IgnoredAny = map.next_value()?;
                }
            }
        }
        Ok(())
    }
}

struct BoundedVecWriter {
    bytes: Vec<u8>,
    limit: usize,
    limit_exceeded: bool,
}

impl BoundedVecWriter {
    fn new(limit: usize) -> Self {
        Self {
            bytes: Vec::with_capacity(limit.min(64 * 1024)),
            limit,
            limit_exceeded: false,
        }
    }

    fn into_inner(self) -> Vec<u8> {
        self.bytes
    }
}

impl Write for BoundedVecWriter {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let Some(next_len) = self.bytes.len().checked_add(buffer.len()) else {
            self.limit_exceeded = true;
            return Err(io::Error::other("snapshot payload length overflow"));
        };
        if next_len > self.limit {
            self.limit_exceeded = true;
            return Err(io::Error::other(
                "snapshot payload exceeds configured limit",
            ));
        }
        self.bytes.extend_from_slice(buffer);
        Ok(buffer.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn validate_graph_counts(
    graph: &SparseGraphSnapshot,
    limits: SnapshotLimits,
) -> Result<(), SnapshotError> {
    if graph.neurons.len() > limits.max_neurons {
        return Err(SnapshotError::ResourceLimitExceeded("neuron count"));
    }
    if graph.synapses.len() > limits.max_synapses {
        return Err(SnapshotError::ResourceLimitExceeded("synapse count"));
    }
    if graph.pending_events.len() > limits.max_pending_events {
        return Err(SnapshotError::ResourceLimitExceeded("pending event count"));
    }
    Ok(())
}

fn read_u16(bytes: &[u8], offset: usize) -> u16 {
    u16::from_le_bytes([bytes[offset], bytes[offset + 1]])
}

fn read_u64(bytes: &[u8], offset: usize) -> u64 {
    u64::from_le_bytes([
        bytes[offset],
        bytes[offset + 1],
        bytes[offset + 2],
        bytes[offset + 3],
        bytes[offset + 4],
        bytes[offset + 5],
        bytes[offset + 6],
        bytes[offset + 7],
    ])
}

impl From<LifParameters> for LifParametersSnapshot {
    fn from(value: LifParameters) -> Self {
        Self {
            dt_ms: value.dt_ms,
            tau_m_ms: value.tau_m_ms,
            resting_potential_mv: value.resting_potential_mv,
            reset_potential_mv: value.reset_potential_mv,
            threshold_potential_mv: value.threshold_potential_mv,
            membrane_resistance_mohm: value.membrane_resistance_mohm,
            refractory_period_ms: value.refractory_period_ms,
        }
    }
}

impl LifParametersSnapshot {
    fn into_parameters(self) -> LifParameters {
        LifParameters {
            dt_ms: self.dt_ms,
            tau_m_ms: self.tau_m_ms,
            resting_potential_mv: self.resting_potential_mv,
            reset_potential_mv: self.reset_potential_mv,
            threshold_potential_mv: self.threshold_potential_mv,
            membrane_resistance_mohm: self.membrane_resistance_mohm,
            refractory_period_ms: self.refractory_period_ms,
        }
    }
}

impl From<NeuronState> for NeuronStateSnapshot {
    fn from(value: NeuronState) -> Self {
        Self {
            membrane_potential_mv: value.membrane_potential_mv,
            simulation_time_ms: value.simulation_time_ms,
            refractory_until_ms: value.refractory_until_ms,
            spike_count: value.spike_count,
        }
    }
}

impl NeuronStateSnapshot {
    fn into_state(self) -> NeuronState {
        NeuronState {
            membrane_potential_mv: self.membrane_potential_mv,
            simulation_time_ms: self.simulation_time_ms,
            refractory_until_ms: self.refractory_until_ms,
            spike_count: self.spike_count,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::plasticity::{
        HebbianConfig, HebbianEngine, HomeostasisConfig, HomeostasisEngine, LearningEventLog,
        MAX_LEARNING_EVENT_LOG_CAPACITY, PlasticityMode, StdpConfig, StdpEngine,
    };
    use crate::{SimStep, SynapsePolarity};

    use super::*;

    fn encoded_fixture() -> Vec<u8> {
        let config = CoreConfig::new("snapshot-unit").unwrap();
        let mut graph = SparseGraph::new();
        let neuron = graph.add_neuron().unwrap();
        let parameters = LifParameters {
            dt_ms: 1.0,
            tau_m_ms: 10.0,
            resting_potential_mv: -65.0,
            reset_potential_mv: -65.0,
            threshold_potential_mv: -50.0,
            membrane_resistance_mohm: 100.0,
            refractory_period_ms: 2.0,
        };
        let model = LifNeuron::new(parameters, -65.0, 0.0).unwrap();
        let models = BTreeMap::from([(neuron, model)]);
        SnapshotCodec::encode(&config, &graph, &models, 1).unwrap()
    }

    fn rebuild_with_payload(mut header: Vec<u8>, payload: &[u8]) -> Vec<u8> {
        header[22..30].copy_from_slice(&(payload.len() as u64).to_le_bytes());
        let digest = Sha256::digest(payload);
        header[30..HEADER_LEN].copy_from_slice(&digest);
        header.extend_from_slice(payload);
        header
    }

    #[test]
    fn configured_limits_cannot_exceed_documented_safety_ceilings() {
        let config = CoreConfig::new("limit-ceilings").unwrap();
        let graph = SparseGraph::new();
        let models = BTreeMap::new();
        let encoded = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();
        let defaults = SnapshotLimits::default();
        let over_limit = [
            SnapshotLimits {
                max_payload_bytes: MAX_SNAPSHOT_PAYLOAD_BYTES + 1,
                ..defaults
            },
            SnapshotLimits {
                max_neurons: MAX_SNAPSHOT_NEURONS + 1,
                ..defaults
            },
            SnapshotLimits {
                max_synapses: MAX_SNAPSHOT_SYNAPSES + 1,
                ..defaults
            },
            SnapshotLimits {
                max_pending_events: MAX_SNAPSHOT_PENDING_EVENTS + 1,
                ..defaults
            },
            SnapshotLimits {
                max_lif_models: MAX_SNAPSHOT_LIF_MODELS + 1,
                ..defaults
            },
        ];

        for limits in over_limit {
            assert!(matches!(
                SnapshotCodec::encode_with_limits(&config, &graph, &models, 1, limits),
                Err(SnapshotError::ResourceLimitExceeded(_))
            ));
            assert!(matches!(
                SnapshotCodec::decode_with_limits(&encoded, limits),
                Err(SnapshotError::ResourceLimitExceeded(_))
            ));
        }
    }

    #[test]
    fn decoder_rejects_non_finite_or_invalid_lif_state_after_checksum_passes() {
        let encoded = encoded_fixture();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        payload["lif_neurons"][0]["state"]["membrane_potential_mv"] = serde_json::json!(-50.0);
        let payload = serde_json::to_vec(&payload).unwrap();
        let corrupted = rebuild_with_payload(encoded[..HEADER_LEN].to_vec(), &payload);

        assert!(matches!(
            SnapshotCodec::decode(&corrupted),
            Err(SnapshotError::Neuron(_))
        ));
    }

    #[test]
    fn decoder_rejects_unknown_mandatory_fields_after_checksum_passes() {
        let encoded = encoded_fixture();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        payload["unknown_mandatory_field"] = serde_json::json!(true);
        let payload = serde_json::to_vec(&payload).unwrap();
        let corrupted = rebuild_with_payload(encoded[..HEADER_LEN].to_vec(), &payload);

        assert!(matches!(
            SnapshotCodec::decode(&corrupted),
            Err(SnapshotError::InvalidPayload(_))
        ));
    }

    #[test]
    fn decoder_rejects_non_numeric_lif_state_after_checksum_passes() {
        let encoded = encoded_fixture();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        payload["lif_neurons"][0]["state"]["membrane_potential_mv"] = serde_json::Value::Null;
        let payload = serde_json::to_vec(&payload).unwrap();
        let corrupted = rebuild_with_payload(encoded[..HEADER_LEN].to_vec(), &payload);

        assert!(matches!(
            SnapshotCodec::decode(&corrupted),
            Err(SnapshotError::InvalidPayload(_))
        ));
    }

    #[test]
    fn decoder_rejects_unsupported_neuron_model_descriptor() {
        let encoded = encoded_fixture();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        payload["lif_neurons"][0]["model_id"] = serde_json::json!("unknown.model");
        let payload = serde_json::to_vec(&payload).unwrap();
        let corrupted = rebuild_with_payload(encoded[..HEADER_LEN].to_vec(), &payload);

        assert!(matches!(
            SnapshotCodec::decode(&corrupted),
            Err(SnapshotError::InvalidNeuronModel(_))
        ));
    }

    #[test]
    fn decoder_enforces_collection_limits_before_typed_vector_materialization() {
        let encoded = encoded_fixture();
        let header = encoded[..HEADER_LEN].to_vec();
        let limits = SnapshotLimits {
            max_neurons: 1,
            max_lif_models: 1,
            ..SnapshotLimits::default()
        };

        let mut neuron_payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        neuron_payload["graph"]["neurons"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!("not a neuron DTO"));
        let bytes = serde_json::to_vec(&neuron_payload).unwrap();
        let corrupted = rebuild_with_payload(header.clone(), &bytes);
        assert!(matches!(
            SnapshotCodec::decode_with_limits(&corrupted, limits),
            Err(SnapshotError::ResourceLimitExceeded("neuron count"))
        ));

        let mut allocator_payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        allocator_payload["graph"]["neuron_allocator"]["slots"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!("not a slot DTO"));
        let bytes = serde_json::to_vec(&allocator_payload).unwrap();
        let corrupted = rebuild_with_payload(header.clone(), &bytes);
        assert!(matches!(
            SnapshotCodec::decode_with_limits(&corrupted, limits),
            Err(SnapshotError::ResourceLimitExceeded(
                "neuron allocator slot count"
            ))
        ));

        let mut model_payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        model_payload["lif_neurons"]
            .as_array_mut()
            .unwrap()
            .push(serde_json::json!("not a LIF model DTO"));
        let bytes = serde_json::to_vec(&model_payload).unwrap();
        let corrupted = rebuild_with_payload(header, &bytes);
        assert!(matches!(
            SnapshotCodec::decode_with_limits(&corrupted, limits),
            Err(SnapshotError::ResourceLimitExceeded("LIF model count"))
        ));
    }

    #[test]
    fn schema_v1_migrates_through_v2_to_v3_without_changing_restored_state() {
        let source = encoded_fixture();
        let source_network = SnapshotCodec::decode(&source).unwrap();

        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();

        assert_eq!(read_u16(&migrated.bytes, 12), 3);
        assert_eq!(migrated.report.source_schema, 1);
        assert_eq!(migrated.report.target_schema, 3);
        assert_eq!(
            migrated.report.applied_migrations,
            vec!["m05-003-v1-to-v2".to_owned(), "m06-003-v2-to-v3".to_owned()]
        );

        let target_network = SnapshotCodec::decode(&migrated.bytes).unwrap();
        assert_eq!(target_network.generation, source_network.generation);
        assert_eq!(
            target_network.config.instance_name(),
            source_network.config.instance_name()
        );
        assert_eq!(
            format!("{:?}", target_network.graph.snapshot().unwrap()),
            format!("{:?}", source_network.graph.snapshot().unwrap())
        );
        assert_eq!(
            target_network.lif_neurons.len(),
            source_network.lif_neurons.len()
        );
        for (neuron_id, source_model) in &source_network.lif_neurons {
            let target_model = target_network.lif_neurons.get(neuron_id).unwrap();
            assert_eq!(target_model.parameters(), source_model.parameters());
            assert_eq!(target_model.state(), source_model.state());
        }
    }

    #[test]
    fn schema_v3_migration_is_idempotent_and_does_not_rewrite_bytes() {
        let source = encoded_fixture();
        let first = SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        let second =
            SnapshotCodec::migrate_to_current(&first.bytes, SnapshotLimits::default()).unwrap();

        assert_eq!(second.bytes, first.bytes);
        assert_eq!(second.report.source_schema, 3);
        assert_eq!(second.report.target_schema, 3);
        assert!(second.report.applied_migrations.is_empty());
    }

    #[test]
    fn schema_v2_rejects_unknown_model_state_tags() {
        let source = encoded_fixture();
        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&migrated.bytes[HEADER_LEN..]).unwrap();
        payload["neuron_models"][0]["model_state"]["kind"] = serde_json::json!("unknown-model");
        let payload = serde_json::to_vec(&payload).unwrap();
        let corrupted = rebuild_with_payload(migrated.bytes[..HEADER_LEN].to_vec(), &payload);

        assert!(matches!(
            SnapshotCodec::decode(&corrupted),
            Err(SnapshotError::InvalidPayload(_))
        ));
    }
    #[test]
    fn schema_v1_empty_network_migrates_to_v3() {
        let config = CoreConfig::new("empty-migration").unwrap();
        let graph = SparseGraph::new();
        let models = BTreeMap::new();
        let source = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();

        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        let restored = SnapshotCodec::decode(&migrated.bytes).unwrap();

        assert_eq!(restored.generation, 1);
        assert_eq!(restored.config.instance_name(), "empty-migration");
        assert!(restored.lif_neurons.is_empty());
        assert_eq!(
            format!("{:?}", restored.graph.snapshot().unwrap()),
            format!("{:?}", graph.snapshot().unwrap())
        );
    }

    #[test]
    fn migration_preserves_reused_neuron_ids_and_pending_graph_state() {
        let config = CoreConfig::new("reused-id-migration").unwrap();
        let mut graph = SparseGraph::new();
        let first = graph.add_neuron().unwrap();
        let removed = graph.add_neuron().unwrap();
        let free_slot = graph.add_neuron().unwrap();
        graph.remove_neuron(free_slot).unwrap();
        graph.remove_neuron(removed).unwrap();
        let reused = graph.add_neuron().unwrap();
        assert_eq!(reused.slot(), removed.slot());
        assert_eq!(reused.generation(), removed.generation() + 1);
        graph
            .add_synapse(first, reused, SynapsePolarity::Excitatory, 0.75, 3)
            .unwrap();
        graph.schedule_spike(first, SimStep::ZERO).unwrap();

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
            (reused, LifNeuron::new(parameters, -64.0, 1.0).unwrap()),
        ]);
        let source = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();

        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        let expected = SnapshotCodec::encode_current(&config, &graph, &models, 1).unwrap();
        assert_eq!(migrated.bytes, expected);

        let restored = SnapshotCodec::decode(&migrated.bytes).unwrap();
        assert_eq!(
            format!("{:?}", restored.graph.snapshot().unwrap()),
            format!("{:?}", graph.snapshot().unwrap())
        );
        assert!(restored.graph.query_neuron(removed).is_err());
        assert!(restored.graph.query_neuron(reused).is_ok());
        assert_eq!(restored.lif_neurons.len(), 2);
    }

    #[test]
    fn migration_preserves_retired_neuron_and_synapse_allocator_slots() {
        let config = CoreConfig::new("retired-allocator-migration").unwrap();
        let mut graph = SparseGraph::new();
        let retired_candidate = graph.add_neuron().unwrap();
        let live = graph.add_neuron().unwrap();
        let target_one = graph.add_neuron().unwrap();
        let target_two = graph.add_neuron().unwrap();
        assert_eq!(retired_candidate.slot(), 0);
        assert_eq!(live.slot(), 1);
        graph.remove_neuron(retired_candidate).unwrap();

        let retired_synapse = graph
            .add_synapse(live, target_one, SynapsePolarity::Excitatory, 0.25, 1)
            .unwrap();
        let active_synapse = graph
            .add_synapse(live, target_two, SynapsePolarity::Inhibitory, 0.75, 2)
            .unwrap();
        assert_eq!(retired_synapse.slot(), 0);
        assert_eq!(active_synapse.slot(), 1);
        graph.remove_synapse(retired_synapse).unwrap();

        let parameters = LifParameters {
            dt_ms: 1.0,
            tau_m_ms: 10.0,
            resting_potential_mv: -65.0,
            reset_potential_mv: -65.0,
            threshold_potential_mv: -50.0,
            membrane_resistance_mohm: 100.0,
            refractory_period_ms: 2.0,
        };
        let models = BTreeMap::from([(live, LifNeuron::new(parameters, -65.0, 0.0).unwrap())]);
        let encoded = SnapshotCodec::encode(&config, &graph, &models, 3).unwrap();
        let mut payload: serde_json::Value =
            serde_json::from_slice(&encoded[HEADER_LEN..]).unwrap();
        payload["graph"]["neuron_allocator"]["slots"][0]["generation"] =
            serde_json::json!(u32::MAX);
        payload["graph"]["neuron_allocator"]["slots"][0]["occupied"] = serde_json::json!(false);
        payload["graph"]["neuron_allocator"]["slots"][0]["retired"] = serde_json::json!(true);
        payload["graph"]["neuron_allocator"]["free"] = serde_json::json!([]);
        payload["graph"]["synapse_allocator"]["slots"][0]["generation"] =
            serde_json::json!(u32::MAX);
        payload["graph"]["synapse_allocator"]["slots"][0]["occupied"] = serde_json::json!(false);
        payload["graph"]["synapse_allocator"]["slots"][0]["retired"] = serde_json::json!(true);
        payload["graph"]["synapse_allocator"]["free"] = serde_json::json!([]);
        let payload = serde_json::to_vec(&payload).unwrap();
        let source = rebuild_with_payload(encoded[..HEADER_LEN].to_vec(), &payload);

        let source_network = SnapshotCodec::decode(&source).unwrap();
        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        let mut restored = SnapshotCodec::decode(&migrated.bytes).unwrap();
        assert_eq!(
            format!("{:?}", restored.graph.snapshot().unwrap()),
            format!("{:?}", source_network.graph.snapshot().unwrap())
        );
        assert_eq!(restored.lif_neurons.len(), 1);
        assert!(restored.graph.query_neuron(live).is_ok());
        assert_eq!(
            restored.graph.synapse(active_synapse).unwrap().id,
            active_synapse
        );
        let next_neuron = restored.graph.add_neuron().unwrap();
        assert_eq!(
            next_neuron.slot(),
            4,
            "retired neuron slot zero must not be reused"
        );
        let next_synapse = restored
            .graph
            .add_synapse(live, target_one, SynapsePolarity::Excitatory, 0.5, 1)
            .unwrap();
        assert_eq!(
            next_synapse.slot(),
            2,
            "retired synapse slot zero must not be reused"
        );
    }

    #[test]
    fn migration_preserves_weighted_delayed_events_and_distinct_lif_states() {
        let config = CoreConfig::new("weighted-delayed-multi-model-migration").unwrap();
        let mut graph = SparseGraph::new();
        let source_a = graph.add_neuron().unwrap();
        let source_b = graph.add_neuron().unwrap();
        let target_c = graph.add_neuron().unwrap();
        let target_d = graph.add_neuron().unwrap();

        graph
            .add_synapse(source_a, target_c, SynapsePolarity::Excitatory, 0.25, 3)
            .unwrap();
        graph
            .add_synapse(source_a, target_d, SynapsePolarity::Inhibitory, 0.75, 1)
            .unwrap();
        graph
            .add_synapse(source_b, target_c, SynapsePolarity::Inhibitory, 0.50, 2)
            .unwrap();
        graph
            .add_synapse(source_b, target_d, SynapsePolarity::Excitatory, 0.90, 4)
            .unwrap();
        graph
            .add_synapse(target_c, target_d, SynapsePolarity::Excitatory, 0.33, 3)
            .unwrap();

        graph.schedule_spike(source_a, SimStep::ZERO).unwrap();
        graph.schedule_spike(source_b, SimStep::ZERO).unwrap();
        assert_eq!(graph.drain_due(SimStep::new(1)).unwrap().len(), 1);
        assert_eq!(graph.drain_due(SimStep::new(2)).unwrap().len(), 1);
        graph.schedule_spike(target_c, SimStep::new(2)).unwrap();

        let parameters_a = LifParameters {
            dt_ms: 1.0,
            tau_m_ms: 10.0,
            resting_potential_mv: -65.0,
            reset_potential_mv: -65.0,
            threshold_potential_mv: -50.0,
            membrane_resistance_mohm: 100.0,
            refractory_period_ms: 2.0,
        };
        let parameters_b = LifParameters {
            dt_ms: 0.5,
            tau_m_ms: 5.0,
            resting_potential_mv: -70.0,
            reset_potential_mv: -68.0,
            threshold_potential_mv: -55.0,
            membrane_resistance_mohm: 50.0,
            refractory_period_ms: 1.5,
        };
        let parameters_c = LifParameters {
            dt_ms: 2.5,
            tau_m_ms: 30.0,
            resting_potential_mv: -62.0,
            reset_potential_mv: -63.0,
            threshold_potential_mv: -48.0,
            membrane_resistance_mohm: 80.0,
            refractory_period_ms: 0.75,
        };
        let parameters_d = LifParameters {
            dt_ms: 0.25,
            tau_m_ms: 4.0,
            resting_potential_mv: -68.0,
            reset_potential_mv: -67.0,
            threshold_potential_mv: -52.0,
            membrane_resistance_mohm: 120.0,
            refractory_period_ms: 0.0,
        };
        let mut models = BTreeMap::from([
            (source_a, LifNeuron::new(parameters_a, -65.0, 0.25).unwrap()),
            (source_b, LifNeuron::new(parameters_b, -60.0, 2.25).unwrap()),
            (target_c, LifNeuron::new(parameters_c, -61.0, 5.5).unwrap()),
            (
                target_d,
                LifNeuron::new(parameters_d, -64.0, 9.125).unwrap(),
            ),
        ]);
        models.get_mut(&source_a).unwrap().step(12.0).unwrap();
        models.get_mut(&source_b).unwrap().step(20.0).unwrap();
        models.get_mut(&target_c).unwrap().step(0.0).unwrap();
        models.get_mut(&target_d).unwrap().step(3.0).unwrap();

        assert_eq!(models[&source_a].state().spike_count, 1);
        assert_eq!(models[&source_a].state().refractory_until_ms, Some(3.25));
        assert_eq!(models[&source_b].state().spike_count, 1);
        assert_eq!(models[&source_b].state().refractory_until_ms, Some(4.25));
        assert_eq!(models[&target_d].state().spike_count, 1);
        assert_eq!(models[&target_d].state().refractory_until_ms, None);

        let source = SnapshotCodec::encode(&config, &graph, &models, 9).unwrap();
        let source_network = SnapshotCodec::decode(&source).unwrap();
        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        let expected = SnapshotCodec::encode_current(&config, &graph, &models, 9).unwrap();
        assert_eq!(migrated.bytes, expected);

        let restored = SnapshotCodec::decode(&migrated.bytes).unwrap();
        assert_eq!(restored.generation, 9);
        assert_eq!(
            format!("{:?}", restored.graph.snapshot().unwrap()),
            format!("{:?}", source_network.graph.snapshot().unwrap())
        );
        assert_eq!(restored.graph.current_step(), SimStep::new(2));
        assert_eq!(restored.lif_neurons.len(), 4);
        for (neuron_id, source_model) in &source_network.lif_neurons {
            let target_model = restored.lif_neurons.get(neuron_id).unwrap();
            assert_eq!(target_model.descriptor(), source_model.descriptor());
            assert_eq!(target_model.parameters(), source_model.parameters());
            assert_eq!(target_model.state(), source_model.state());
        }

        let mut source_graph = source_network.graph;
        let mut restored_graph = restored.graph;
        for step in 3..=5 {
            assert_eq!(
                restored_graph.drain_due(SimStep::new(step)).unwrap(),
                source_graph.drain_due(SimStep::new(step)).unwrap(),
                "pending weighted/delayed event mismatch at step {step}"
            );
        }
        assert_eq!(
            format!("{:?}", restored_graph.snapshot().unwrap()),
            format!("{:?}", source_graph.snapshot().unwrap())
        );
    }

    #[test]
    fn migration_repeats_the_same_v1_input_deterministically() {
        let source = encoded_fixture();
        let first = SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        let second = SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();

        assert_eq!(first.bytes, second.bytes);
        assert_eq!(
            first.report.applied_migrations,
            second.report.applied_migrations
        );
    }

    #[test]
    fn migration_enforces_payload_limit_on_the_target_schema() {
        let source = encoded_fixture();
        let source_payload_len = read_u64(&source, 22) as usize;
        let limits = SnapshotLimits {
            max_payload_bytes: source_payload_len,
            ..SnapshotLimits::default()
        };

        assert!(SnapshotCodec::decode_with_limits(&source, limits).is_ok());
        assert!(SnapshotCodec::migrate_to_current(&source, limits).is_err());
    }

    #[test]
    fn migration_rejects_unknown_v1_fields_after_checksum_passes() {
        let source = encoded_fixture();
        let mut payload: serde_json::Value = serde_json::from_slice(&source[HEADER_LEN..]).unwrap();
        payload["unexpected_migration_field"] = serde_json::json!(true);
        let payload = serde_json::to_vec(&payload).unwrap();
        let malformed = rebuild_with_payload(source[..HEADER_LEN].to_vec(), &payload);

        assert!(matches!(
            SnapshotCodec::migrate_to_current(&malformed, SnapshotLimits::default()),
            Err(SnapshotError::InvalidPayload(_))
        ));
        assert!(SnapshotCodec::decode(&source).is_ok());
    }

    #[test]
    fn migration_fails_closed_for_unsupported_format_and_future_schema() {
        let source = encoded_fixture();

        let mut unsupported_format = source.clone();
        unsupported_format[10..12].copy_from_slice(&(FORMAT_VERSION + 1).to_le_bytes());
        assert!(matches!(
            SnapshotCodec::migrate_to_current(&unsupported_format, SnapshotLimits::default()),
            Err(SnapshotError::UnsupportedFormatVersion(_))
        ));

        let mut future_schema = source;
        future_schema[12..14].copy_from_slice(&(SCHEMA_VERSION_CURRENT + 1).to_le_bytes());
        assert!(matches!(
            SnapshotCodec::migrate_to_current(&future_schema, SnapshotLimits::default()),
            Err(SnapshotError::UnsupportedSchemaVersion(_))
        ));
    }

    #[test]
    fn migration_enforces_neuron_and_model_count_limits_before_conversion() {
        let config = CoreConfig::new("migration-resource-limits").unwrap();
        let mut graph = SparseGraph::new();
        let first = graph.add_neuron().unwrap();
        let second = graph.add_neuron().unwrap();
        graph
            .add_synapse(first, second, SynapsePolarity::Excitatory, 0.5, 1)
            .unwrap();
        graph.schedule_spike(first, SimStep::ZERO).unwrap();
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
            (second, LifNeuron::new(parameters, -65.0, 0.0).unwrap()),
        ]);
        let source = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();

        let limits = [
            SnapshotLimits {
                max_neurons: 1,
                ..SnapshotLimits::default()
            },
            SnapshotLimits {
                max_synapses: 0,
                ..SnapshotLimits::default()
            },
            SnapshotLimits {
                max_pending_events: 0,
                ..SnapshotLimits::default()
            },
            SnapshotLimits {
                max_lif_models: 1,
                ..SnapshotLimits::default()
            },
        ];
        for limits in limits {
            assert!(matches!(
                SnapshotCodec::migrate_to_current(&source, limits),
                Err(SnapshotError::ResourceLimitExceeded(_))
            ));
        }
    }

    #[test]
    fn migration_output_validation_rejects_wrong_schema_and_invalid_model_state() {
        let source = encoded_fixture();
        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();

        assert!(matches!(
            validate_migration_output(
                &migrated.bytes,
                SCHEMA_VERSION_CURRENT + 1,
                SnapshotLimits::default()
            ),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));

        let mut payload: serde_json::Value =
            serde_json::from_slice(&migrated.bytes[HEADER_LEN..]).unwrap();
        payload["neuron_models"][0]["model_state"]["kind"] = serde_json::json!("unknown-model");
        let payload = serde_json::to_vec(&payload).unwrap();
        let corrupted = rebuild_with_payload(migrated.bytes[..HEADER_LEN].to_vec(), &payload);

        assert!(matches!(
            validate_migration_output(
                &corrupted,
                SCHEMA_VERSION_CURRENT,
                SnapshotLimits::default()
            ),
            Err(SnapshotError::InvalidPayload(_))
        ));
    }

    #[test]
    fn migration_registry_rejects_missing_duplicate_and_non_monotonic_edges() {
        assert!(matches!(
            resolve_migration_path_from(&[], 1, 2),
            Err(SnapshotError::MissingMigrationPath {
                source_schema: 1,
                target_schema: 2
            })
        ));

        let duplicate = [
            MigrationStep {
                source_schema: 1,
                target_schema: 2,
                id: "first",
            },
            MigrationStep {
                source_schema: 1,
                target_schema: 3,
                id: "duplicate",
            },
        ];
        assert!(matches!(
            resolve_migration_path_from(&duplicate, 1, 3),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));

        let non_monotonic = [
            MigrationStep {
                source_schema: 1,
                target_schema: 2,
                id: "upgrade",
            },
            MigrationStep {
                source_schema: 2,
                target_schema: 1,
                id: "downgrade",
            },
        ];
        assert!(matches!(
            resolve_migration_path_from(&non_monotonic, 1, 3),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));
    }

    #[test]
    fn migration_registry_resolves_only_explicit_monotonic_paths() {
        let steps = [
            MigrationStep {
                source_schema: 1,
                target_schema: 2,
                id: "one-to-two",
            },
            MigrationStep {
                source_schema: 2,
                target_schema: 3,
                id: "two-to-three",
            },
        ];
        let path = resolve_migration_path_from(&steps, 1, 3).unwrap();
        assert_eq!(
            path.iter().map(|step| step.id).collect::<Vec<_>>(),
            vec!["one-to-two", "two-to-three"]
        );
        assert!(matches!(
            resolve_migration_path_from(&steps, 3, 1),
            Err(SnapshotError::MissingMigrationPath { .. })
        ));
    }

    #[test]
    fn migration_registry_rejects_skipped_edges_and_invalid_ids() {
        let skipped = [MigrationStep {
            source_schema: 1,
            target_schema: 3,
            id: "v1-to-v3",
        }];
        assert!(matches!(
            resolve_migration_path_from(&skipped, 1, 3),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));

        let empty_id = [MigrationStep {
            source_schema: 1,
            target_schema: 2,
            id: "",
        }];
        assert!(matches!(
            resolve_migration_path_from(&empty_id, 1, 2),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));

        let duplicate_ids = [
            MigrationStep {
                source_schema: 1,
                target_schema: 2,
                id: "same-id",
            },
            MigrationStep {
                source_schema: 2,
                target_schema: 3,
                id: "same-id",
            },
        ];
        assert!(matches!(
            resolve_migration_path_from(&duplicate_ids, 1, 3),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));

        let duplicate_edges = [
            MigrationStep {
                source_schema: 1,
                target_schema: 2,
                id: "first",
            },
            MigrationStep {
                source_schema: 1,
                target_schema: 2,
                id: "second",
            },
        ];
        assert!(matches!(
            resolve_migration_path_from(&duplicate_edges, 1, 2),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));
    }

    #[test]
    fn migration_registry_enforces_maximum_chain_length() {
        let steps = (1..=MAX_MIGRATION_STEPS + 1)
            .map(|version| MigrationStep {
                source_schema: version as u16,
                target_schema: version as u16 + 1,
                id: match version {
                    1 => "step-1",
                    2 => "step-2",
                    3 => "step-3",
                    4 => "step-4",
                    5 => "step-5",
                    6 => "step-6",
                    7 => "step-7",
                    8 => "step-8",
                    _ => "step-9",
                },
            })
            .collect::<Vec<_>>();

        assert!(matches!(
            resolve_migration_path_from(&steps, 1, (MAX_MIGRATION_STEPS + 2) as u16),
            Err(SnapshotError::InvalidMigrationRegistry(_))
        ));
    }

    #[test]
    fn schema_v2_rejects_unknown_nested_fields_and_model_descriptor_mismatch() {
        let source = encoded_fixture();
        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();

        let mut unknown_field: serde_json::Value =
            serde_json::from_slice(&migrated.bytes[HEADER_LEN..]).unwrap();
        unknown_field["neuron_models"][0]["model_state"]["data"]["unexpected"] =
            serde_json::json!(true);
        let payload = serde_json::to_vec(&unknown_field).unwrap();
        let corrupted = rebuild_with_payload(migrated.bytes[..HEADER_LEN].to_vec(), &payload);
        assert!(matches!(
            SnapshotCodec::decode(&corrupted),
            Err(SnapshotError::InvalidPayload(_))
        ));

        let mut mismatched_descriptor: serde_json::Value =
            serde_json::from_slice(&migrated.bytes[HEADER_LEN..]).unwrap();
        mismatched_descriptor["neuron_models"][0]["model_id"] =
            serde_json::json!("neuralcore.other");
        let payload = serde_json::to_vec(&mismatched_descriptor).unwrap();
        let corrupted = rebuild_with_payload(migrated.bytes[..HEADER_LEN].to_vec(), &payload);
        assert!(matches!(
            SnapshotCodec::decode(&corrupted),
            Err(SnapshotError::InvalidNeuronModel(_))
        ));
    }

    #[test]
    fn hc_035_preserves_v1_writer_and_v1_v2_v3_snapshot_migration() {
        let config = CoreConfig::new("hc-035-compatibility").unwrap();
        let mut graph = SparseGraph::new();
        let neuron = graph.add_neuron().unwrap();
        let edge_target = graph.add_neuron().unwrap();
        graph
            .add_synapse(neuron, edge_target, SynapsePolarity::Excitatory, 0.75, 2)
            .unwrap();
        let models = BTreeMap::new();

        let legacy_v1 = SnapshotCodec::encode(&config, &graph, &models, 42).unwrap();
        assert_eq!(read_u16(&legacy_v1, 12), SCHEMA_VERSION_V1);
        let current_v3 = SnapshotCodec::encode_current(&config, &graph, &models, 42).unwrap();
        assert_eq!(read_u16(&current_v3, 12), SCHEMA_VERSION_CURRENT);
        assert!(
            SnapshotCodec::decode(&current_v3)
                .unwrap()
                .plasticity
                .is_none()
        );

        let migrated_v1 =
            SnapshotCodec::migrate_to_current(&legacy_v1, SnapshotLimits::default()).unwrap();
        assert_eq!(
            migrated_v1.report.applied_migrations,
            vec!["m05-003-v1-to-v2".to_owned(), "m06-003-v2-to-v3".to_owned()]
        );
        let legacy_network = SnapshotCodec::decode(&legacy_v1).unwrap();
        let migrated_network = SnapshotCodec::decode(&migrated_v1.bytes).unwrap();
        assert_eq!(migrated_network.generation, legacy_network.generation);
        assert_eq!(
            migrated_network.graph.snapshot().unwrap(),
            legacy_network.graph.snapshot().unwrap()
        );
        assert!(migrated_network.plasticity.is_none());

        let historical_v2 = SnapshotCodec::encode_v2_with_limits(
            &config,
            &graph,
            &models,
            42,
            SnapshotLimits::default(),
        )
        .unwrap();
        assert_eq!(read_u16(&historical_v2, 12), SCHEMA_VERSION_V2);
        let migrated_v2 =
            SnapshotCodec::migrate_to_current(&historical_v2, SnapshotLimits::default()).unwrap();
        assert_eq!(
            migrated_v2.report.applied_migrations,
            vec!["m06-003-v2-to-v3".to_owned()]
        );
    }

    #[test]
    fn hc_039_bounds_snapshot_encoding_at_payload_and_log_capacity_limits() {
        let config = CoreConfig::new("hc-039-payload-bound").unwrap();
        let mut graph = SparseGraph::new();
        let neuron = graph.add_neuron().unwrap();
        let homeostasis =
            HomeostasisEngine::new(HomeostasisConfig::default(), vec![neuron], &graph).unwrap();
        let coordinator = PlasticityCoordinator::new(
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
            Some(homeostasis),
            LearningEventLog::new(MAX_LEARNING_EVENT_LOG_CAPACITY).unwrap(),
        )
        .unwrap();
        assert_eq!(
            coordinator.event_log().capacity(),
            MAX_LEARNING_EVENT_LOG_CAPACITY
        );

        let limits = SnapshotLimits {
            max_payload_bytes: 64,
            ..SnapshotLimits::default()
        };
        assert!(matches!(
            SnapshotCodec::encode_current_with_plasticity_and_limits(
                &config,
                &graph,
                &BTreeMap::new(),
                1,
                Some(&coordinator),
                limits,
            ),
            Err(SnapshotError::ResourceLimitExceeded("payload bytes"))
        ));
    }
    #[test]
    fn hc_022_migrates_schema_v2_to_v3_without_plasticity_state() {
        let config = CoreConfig::new("v2-to-v3-migration").unwrap();
        let mut graph = SparseGraph::new();
        graph.add_neuron().unwrap();
        let models = BTreeMap::new();
        let source = SnapshotCodec::encode_v2_with_limits(
            &config,
            &graph,
            &models,
            9,
            SnapshotLimits::default(),
        )
        .unwrap();
        assert_eq!(read_u16(&source, 12), SCHEMA_VERSION_V2);

        let source_network = SnapshotCodec::decode(&source).unwrap();
        let migrated =
            SnapshotCodec::migrate_to_current(&source, SnapshotLimits::default()).unwrap();
        assert_eq!(read_u16(&migrated.bytes, 12), SCHEMA_VERSION_CURRENT);
        assert_eq!(migrated.report.applied_migrations, vec!["m06-003-v2-to-v3"]);

        let restored = SnapshotCodec::decode(&migrated.bytes).unwrap();
        assert_eq!(restored.generation, source_network.generation);
        assert_eq!(
            format!("{:?}", restored.graph.snapshot().unwrap()),
            format!("{:?}", source_network.graph.snapshot().unwrap())
        );
        assert!(restored.plasticity.is_none());
    }

    #[test]
    fn hc_036_preflights_all_variable_length_plasticity_arrays() {
        let limits = SnapshotLimits {
            max_neurons: 1,
            max_synapses: 1,
            ..SnapshotLimits::default()
        };
        let stdp_payload = serde_json::json!({
            "graph": {},
            "neuron_models": [],
            "plasticity": {
                "stdp": { "traces": [null, null] },
                "homeostasis": null,
                "event_log": { "events": [] }
            }
        });
        assert!(matches!(
            preflight_payload(&serde_json::to_vec(&stdp_payload).unwrap(), limits),
            Err(SnapshotError::ResourceLimitExceeded(
                "plasticity STDP trace count"
            ))
        ));

        let population_payload = serde_json::json!({
            "graph": {},
            "neuron_models": [],
            "plasticity": {
                "stdp": null,
                "homeostasis": { "population": [null, null], "spike_counts": [] },
                "event_log": { "events": [] }
            }
        });
        assert!(matches!(
            preflight_payload(&serde_json::to_vec(&population_payload).unwrap(), limits),
            Err(SnapshotError::ResourceLimitExceeded(
                "plasticity population count"
            ))
        ));

        let counters_payload = serde_json::json!({
            "graph": {},
            "neuron_models": [],
            "plasticity": {
                "stdp": null,
                "homeostasis": { "population": [null], "spike_counts": [null, null] },
                "event_log": { "events": [] }
            }
        });
        assert!(matches!(
            preflight_payload(&serde_json::to_vec(&counters_payload).unwrap(), limits),
            Err(SnapshotError::ResourceLimitExceeded(
                "plasticity spike-count entry count"
            ))
        ));

        let event_values = vec!["null"; MAX_LEARNING_EVENT_LOG_CAPACITY + 1].join(",");
        let event_payload = format!(
            "{{\"graph\":{{}},\"neuron_models\":[],\"plasticity\":{{\"event_log\":{{\"events\":[{event_values}]}}}}}}"
        );
        assert!(matches!(
            preflight_payload(event_payload.as_bytes(), SnapshotLimits::default()),
            Err(SnapshotError::ResourceLimitExceeded("learning event count"))
        ));
    }
}
