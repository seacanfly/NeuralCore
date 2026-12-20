//! NeuralCore public library entry point.
//!
//! M02 adds a deterministic single-neuron LIF model and replaceable model
//! contract. M03 adds sparse graph identity and deterministic delayed event
//! delivery; M04 adds selective sparse activation; M05 adds versioned in-memory
//! snapshots and restore. Atomic disk persistence and schema migration remain planned.

#![forbid(unsafe_code)]

pub mod activation;
pub mod adapters;
pub mod contracts;
pub mod domain;
pub mod graph;
pub mod neuron;
pub mod persistence;
pub mod runtime;
pub mod simulation;

pub use activation::{
    ActivationEngine, ActivationErrorKind, ActivationFailure, ActivationOutcome, ActivationPolicy,
    AllowAllGate, InputGate, RegionAssignments, ThresholdInhibitionPolicy, TopKPerRegionPolicy,
};
pub use contracts::NeuronModel;
pub use domain::{
    ActivationBudget, ActivationCandidate, ActivationDecision, ActivationQualityMetrics,
    ActivationReport, ActivationStats, ActivationTraceRecord, CancellationReason,
    CancelledSynapticEvent, CoreConfig, CoreError, DeliveredSynapticEvent, GateDecision,
    GraphError, GraphStats, HealthReport, HealthStatus, LifParameters, NeuronError, NeuronId,
    NeuronModelDescriptor, NeuronRemovalReport, NeuronState, NeuronStep, NeuronSummary, RegionId,
    ScheduledSynapticEvent, SimStep, SpikeEvent, Synapse, SynapseId, SynapsePolarity,
    SynapseRemovalReport,
};
pub use graph::{GraphSnapshotError, SparseGraph, SparseGraphSnapshot};
pub use persistence::{RestoredNetwork, SnapshotCodec, SnapshotError, SnapshotLimits};
pub use neuron::LifNeuron;
pub use runtime::NeuralCore;
pub use simulation::{BatchError, run_sequence};

/// Version of the NeuralCore package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
