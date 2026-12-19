//! Domain configuration, errors, and value types.

mod config;
mod error;
mod health;
mod neuron;

pub use config::CoreConfig;
pub use error::CoreError;
pub use health::{HealthReport, HealthStatus};
pub use neuron::{
    LifParameters, NeuronError, NeuronModelDescriptor, NeuronState, NeuronStep, SpikeEvent,
};
