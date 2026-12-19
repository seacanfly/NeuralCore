//! Domain types and validation for single-neuron models.

use std::error::Error;
use std::fmt::{Display, Formatter};

/// Frozen parameters for the M02 Leaky Integrate-and-Fire model.
///
/// Units: time in milliseconds, voltage in millivolts, current in
/// nanoamperes, and membrane resistance in megaohms.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifParameters {
    pub dt_ms: f64,
    pub tau_m_ms: f64,
    pub resting_potential_mv: f64,
    pub reset_potential_mv: f64,
    pub threshold_potential_mv: f64,
    pub membrane_resistance_mohm: f64,
    pub refractory_period_ms: f64,
}

impl LifParameters {
    /// Validate all parameters before constructing a neuron.
    pub fn validate(self) -> Result<(), NeuronError> {
        let finite = [
            ("dt_ms", self.dt_ms),
            ("tau_m_ms", self.tau_m_ms),
            ("resting_potential_mv", self.resting_potential_mv),
            ("reset_potential_mv", self.reset_potential_mv),
            ("threshold_potential_mv", self.threshold_potential_mv),
            ("membrane_resistance_mohm", self.membrane_resistance_mohm),
            ("refractory_period_ms", self.refractory_period_ms),
        ];

        for (name, value) in finite {
            if !value.is_finite() {
                return Err(NeuronError::InvalidParameter {
                    name,
                    reason: "must be finite",
                });
            }
        }

        if self.dt_ms <= 0.0 {
            return Err(NeuronError::InvalidParameter {
                name: "dt_ms",
                reason: "must be greater than zero",
            });
        }
        if self.tau_m_ms <= 0.0 {
            return Err(NeuronError::InvalidParameter {
                name: "tau_m_ms",
                reason: "must be greater than zero",
            });
        }
        if self.membrane_resistance_mohm <= 0.0 {
            return Err(NeuronError::InvalidParameter {
                name: "membrane_resistance_mohm",
                reason: "must be greater than zero",
            });
        }
        if self.refractory_period_ms < 0.0 {
            return Err(NeuronError::InvalidParameter {
                name: "refractory_period_ms",
                reason: "must be non-negative",
            });
        }
        if self.threshold_potential_mv <= self.resting_potential_mv {
            return Err(NeuronError::InvalidParameter {
                name: "threshold_potential_mv",
                reason: "must be greater than resting_potential_mv",
            });
        }
        if self.threshold_potential_mv <= self.reset_potential_mv {
            return Err(NeuronError::InvalidParameter {
                name: "threshold_potential_mv",
                reason: "must be greater than reset_potential_mv",
            });
        }

        Ok(())
    }
}

/// Observable state of a neuron model.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeuronState {
    pub membrane_potential_mv: f64,
    pub simulation_time_ms: f64,
    pub refractory_until_ms: Option<f64>,
    pub spike_count: u64,
}

/// One emitted spike event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SpikeEvent {
    pub timestamp_ms: f64,
}

/// Result of one successful integration step.
///
/// `time_ms` is the step endpoint. `membrane_potential_mv` is the state after
/// threshold handling, so it contains the reset voltage when `spike` is set.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct NeuronStep {
    pub time_ms: f64,
    pub membrane_potential_mv: f64,
    pub spike: Option<SpikeEvent>,
    pub refractory_until_ms: Option<f64>,
}

/// Stable identity returned by a replaceable neuron-model implementation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeuronModelDescriptor {
    pub model_id: &'static str,
    pub version: &'static str,
}

/// Errors returned by neuron models.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NeuronError {
    InvalidParameter {
        name: &'static str,
        reason: &'static str,
    },
    InvalidInitialState {
        reason: &'static str,
    },
    NonFiniteInput,
    NumericalOverflow {
        operation: &'static str,
    },
    SpikeCountOverflow,
}

impl Display for NeuronError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidParameter { name, reason } => {
                write!(formatter, "invalid parameter {name}: {reason}")
            }
            Self::InvalidInitialState { reason } => {
                write!(formatter, "invalid initial neuron state: {reason}")
            }
            Self::NonFiniteInput => write!(formatter, "input current must be finite"),
            Self::NumericalOverflow { operation } => {
                write!(
                    formatter,
                    "numeric range or precision error during {operation}"
                )
            }
            Self::SpikeCountOverflow => write!(formatter, "spike counter overflow"),
        }
    }
}

impl Error for NeuronError {}
