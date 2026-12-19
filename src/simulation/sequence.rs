//! Model-agnostic sequence runner with explicit partial-progress errors.

use std::error::Error;
use std::fmt::{Display, Formatter};

use crate::contracts::NeuronModel;
use crate::domain::{NeuronError, NeuronStep};

/// Failure from a batch sequence. Earlier successful steps remain committed;
/// the failing step is transactional and later inputs are not processed.
#[derive(Debug, Clone, PartialEq)]
pub struct BatchError {
    /// Zero-based index of the input that failed.
    pub failed_step_index: usize,
    pub source: NeuronError,
    pub completed_steps: Vec<NeuronStep>,
}

impl Display for BatchError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            formatter,
            "simulation batch failed at step {}: {}",
            self.failed_step_index, self.source
        )
    }
}

impl Error for BatchError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.source)
    }
}

/// Run a fixed sequence of input currents through any neuron model.
///
/// The runner is sequential and step-transactional, not whole-batch atomic.
/// On failure it returns the failing index and reports from earlier successful
/// steps; the model remains at the state reached before the failed step.
pub fn run_sequence<M: NeuronModel + ?Sized>(
    model: &mut M,
    input_currents_na: &[f64],
) -> Result<Vec<NeuronStep>, BatchError> {
    let mut completed_steps = Vec::with_capacity(input_currents_na.len());

    for (failed_step_index, input_current_na) in input_currents_na.iter().copied().enumerate() {
        match model.step(input_current_na) {
            Ok(report) => completed_steps.push(report),
            Err(source) => {
                return Err(BatchError {
                    failed_step_index,
                    source,
                    completed_steps,
                });
            }
        }
    }

    Ok(completed_steps)
}
