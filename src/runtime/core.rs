//! Minimal core context.

use crate::contracts::HealthCheck;
use crate::domain::{CoreConfig, HealthReport, HealthStatus};
use crate::VERSION;

/// An initialized NeuralCore library context.
///
/// This is an engineering smoke context only; it does not yet contain a
/// neural network or simulation engine.
#[derive(Clone, Debug)]
pub struct NeuralCore {
    config: CoreConfig,
}

impl NeuralCore {
    /// Construct a context from validated configuration.
    pub fn new(config: CoreConfig) -> Self {
        Self { config }
    }

    /// Return the immutable configuration associated with this context.
    pub fn config(&self) -> &CoreConfig {
        &self.config
    }
}

impl HealthCheck for NeuralCore {
    fn health(&self) -> HealthReport {
        HealthReport {
            status: HealthStatus::Ready,
            instance_name: self.config.instance_name().to_owned(),
            version: VERSION,
        }
    }
}
