//! Domain configuration, errors, and value types.

mod activation;
mod config;
mod error;
mod graph;
mod health;
mod neuron;

pub use activation::{
    ActivationBudget, ActivationCandidate, ActivationDecision, ActivationQualityMetrics,
    ActivationReport, ActivationStats, ActivationTraceRecord, GateDecision, RegionId,
};
pub use config::CoreConfig;
pub use error::CoreError;
pub use graph::{
    CancellationReason, CancelledSynapticEvent, DeliveredSynapticEvent, GraphError, GraphStats,
    NeuronId, NeuronRemovalReport, NeuronSummary, ScheduledSynapticEvent, SimStep, Synapse,
    SynapseId, SynapsePolarity, SynapseRemovalReport,
};
pub use health::{HealthReport, HealthStatus};
pub use neuron::{
    LifParameters, NeuronError, NeuronModelDescriptor, NeuronState, NeuronStep, SpikeEvent,
};
