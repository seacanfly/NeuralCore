//! Domain configuration, errors, and value types.

mod config;
mod error;
mod graph;
mod health;
mod neuron;

pub use config::CoreConfig;
pub use error::CoreError;
pub use graph::{
    CancelledSynapticEvent, CancellationReason, DeliveredSynapticEvent, GraphError, GraphStats,
    NeuronId, NeuronRemovalReport, NeuronSummary, ScheduledSynapticEvent, SimStep, Synapse,
    SynapseId, SynapsePolarity, SynapseRemovalReport,
};
pub use health::{HealthReport, HealthStatus};
pub use neuron::{
    LifParameters, NeuronError, NeuronModelDescriptor, NeuronState, NeuronStep, SpikeEvent,
};
