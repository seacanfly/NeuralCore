//! NeuralCore public library entry point.
//!
//! M02 adds a deterministic single-neuron LIF model and replaceable model
//! contract. M03 adds sparse graph identity and deterministic delayed event
//! delivery; M04 adds selective sparse activation; M05 adds versioned in-memory
//! snapshots and restore. M05-004 adds a separate in-memory module-state migration primitive; snapshot schema migration remains in persistence.

#![deny(unsafe_code)]

pub mod activation;
pub mod adapters;
pub mod contracts;
pub mod domain;
pub mod graph;
pub mod neuron;
pub mod persistence;
pub mod plasticity;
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
pub use graph::{GraphSnapshotError, SparseGraph};
pub use neuron::LifNeuron;
pub use persistence::{
    CommitReport, DurabilityConfirmation, LoadedSnapshot, RecoveryReport, RestoredNetwork,
    SnapshotCodec, SnapshotError, SnapshotLimits, SnapshotSlot, SnapshotStore, SnapshotStoreError,
};
pub use plasticity::{
    DEFAULT_HOMEOSTASIS_FACTOR_MAX, DEFAULT_HOMEOSTASIS_FACTOR_MIN, DEFAULT_HOMEOSTASIS_GAIN,
    DEFAULT_HOMEOSTASIS_WEIGHT_MAX_NA, DEFAULT_LEARNING_EVENT_LOG_CAPACITY,
    DEFAULT_TARGET_RATE_PER_STEP, HOMEOSTASIS_WINDOW_STEPS, HebbianConfig, HebbianEngine,
    HebbianEngineSnapshot, HebbianError, HebbianStepReport, HebbianUpdateReason,
    HebbianWeightUpdate, HomeostasisConfig, HomeostasisEngine, HomeostasisEngineSnapshot,
    HomeostasisError, HomeostasisSpikeCountSnapshot, HomeostasisStepReport,
    HomeostasisUpdateReason, HomeostasisWeightUpdate, LearningEvent, LearningEventDraft,
    LearningEventLog, LearningEventLogConfig, LearningEventLogError, LearningEventLogSnapshot,
    LearningEventReason, LearningRule, MAX_LEARNING_EVENT_LOG_CAPACITY,
    PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION, PlasticityCoordinator,
    PlasticityCoordinatorError, PlasticityCoordinatorSnapshot, PlasticityMode,
    PlasticityStepReport, STDP_SNAPSHOT_SCHEMA_VERSION, StdpConfig, StdpEngine, StdpEngineSnapshot,
    StdpError, StdpStepReport, StdpTraceSnapshot, StdpWeightUpdate,
};
pub use runtime::{
    HARD_MAX_MIGRATION_STEPS, HARD_MAX_PAYLOAD_BYTES, MigratedModuleState, ModuleStateDescriptor,
    ModuleStateMigrationTarget, ModuleStatePackage, NeuralCore, RuntimeStateMigrationDefinition,
    RuntimeStateMigrationError, RuntimeStateMigrationLimits, RuntimeStateMigrationPlan,
    RuntimeStateMigrationRegistry, RuntimeStateMigrationReport,
};
pub use simulation::{BatchError, run_sequence};

/// Version of the NeuralCore package.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
