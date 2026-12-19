//! Replaceable neuron-model capability contract.

use crate::domain::{NeuronError, NeuronModelDescriptor, NeuronState, NeuronStep};

/// A neuron model that can be stepped by a model-agnostic simulation caller.
///
/// Implementations own their numerical state. Callers depend only on this
/// contract and the stable domain reports, not on a concrete neuron model.
pub trait NeuronModel {
    /// Advance the model by one configured time step using a constant input
    /// current in nanoamperes.
    fn step(&mut self, input_current_na: f64) -> Result<NeuronStep, NeuronError>;

    /// Return a copy of the current observable state.
    fn state(&self) -> NeuronState;

    /// Reset voltage and simulation time, clearing refractory state and the
    /// model's spike counter.
    fn reset(
        &mut self,
        initial_voltage_mv: f64,
        start_time_ms: f64,
    ) -> Result<(), NeuronError>;

    /// Identify the concrete implementation without exposing its internals.
    fn descriptor(&self) -> NeuronModelDescriptor;
}
