//! Deterministic Leaky Integrate-and-Fire neuron implementation.

use crate::contracts::NeuronModel;
use crate::domain::{
    LifParameters, NeuronError, NeuronModelDescriptor, NeuronState, NeuronStep, SpikeEvent,
};

/// Single LIF neuron with exact exponential integration for constant input.
#[derive(Debug, Clone)]
pub struct LifNeuron {
    parameters: LifParameters,
    state: NeuronState,
}

impl LifNeuron {
    /// Construct a neuron with validated parameters and explicit initial state.
    pub fn new(
        parameters: LifParameters,
        initial_voltage_mv: f64,
        start_time_ms: f64,
    ) -> Result<Self, NeuronError> {
        parameters.validate()?;
        validate_initial_state(parameters, initial_voltage_mv, start_time_ms)?;

        Ok(Self {
            parameters,
            state: NeuronState {
                membrane_potential_mv: initial_voltage_mv,
                simulation_time_ms: start_time_ms,
                refractory_until_ms: None,
                spike_count: 0,
            },
        })
    }

    /// Return the immutable parameters used by this neuron.
    pub fn parameters(&self) -> LifParameters {
        self.parameters
    }

    /// Reconstruct a validated model from persisted parameters and dynamic state.
    pub(crate) fn from_snapshot_state(
        parameters: LifParameters,
        state: NeuronState,
    ) -> Result<Self, NeuronError> {
        let mut model = Self::new(
            parameters,
            state.membrane_potential_mv,
            state.simulation_time_ms,
        )?;
        if state
            .refractory_until_ms
            .is_some_and(|deadline| !deadline.is_finite() || deadline <= state.simulation_time_ms)
        {
            return Err(NeuronError::InvalidInitialState {
                reason: "refractory deadline must be finite and later than simulation time",
            });
        }
        model.state = state;
        Ok(model)
    }

    fn calculate_step(
        &self,
        input_current_na: f64,
    ) -> Result<(NeuronState, NeuronStep), NeuronError> {
        if !input_current_na.is_finite() {
            return Err(NeuronError::NonFiniteInput);
        }

        let dt_ms = self.parameters.dt_ms;
        let step_end_ms = self.state.simulation_time_ms + dt_ms;
        if !step_end_ms.is_finite() || step_end_ms <= self.state.simulation_time_ms {
            return Err(NeuronError::NumericalOverflow {
                operation: "advancing simulation time at f64 resolution",
            });
        }

        let (active_duration_ms, starting_voltage_mv) = match self.state.refractory_until_ms {
            Some(deadline_ms) if self.state.simulation_time_ms < deadline_ms => {
                if step_end_ms <= deadline_ms {
                    (0.0, self.parameters.reset_potential_mv)
                } else {
                    (
                        step_end_ms - deadline_ms,
                        self.parameters.reset_potential_mv,
                    )
                }
            }
            _ => (dt_ms, self.state.membrane_potential_mv),
        };

        let integrated_voltage_mv = if active_duration_ms == 0.0 {
            self.parameters.reset_potential_mv
        } else {
            let input_voltage_mv = self.parameters.membrane_resistance_mohm * input_current_na;
            if !input_voltage_mv.is_finite() {
                return Err(NeuronError::NumericalOverflow {
                    operation: "multiplying membrane resistance by input current",
                });
            }

            let equilibrium_mv = self.parameters.resting_potential_mv + input_voltage_mv;
            if !equilibrium_mv.is_finite() {
                return Err(NeuronError::NumericalOverflow {
                    operation: "calculating equilibrium membrane potential",
                });
            }

            let exponent = -active_duration_ms / self.parameters.tau_m_ms;
            let decay = exponent.exp();
            if !decay.is_finite() {
                return Err(NeuronError::NumericalOverflow {
                    operation: "calculating exponential decay",
                });
            }

            equilibrium_mv + (starting_voltage_mv - equilibrium_mv) * decay
        };

        if !integrated_voltage_mv.is_finite() {
            return Err(NeuronError::NumericalOverflow {
                operation: "integrating membrane potential",
            });
        }

        let mut next_state = self.state;
        next_state.simulation_time_ms = step_end_ms;
        let mut emitted_spike = None;

        if integrated_voltage_mv >= self.parameters.threshold_potential_mv {
            let next_spike_count = self
                .state
                .spike_count
                .checked_add(1)
                .ok_or(NeuronError::SpikeCountOverflow)?;
            let refractory_until_ms = step_end_ms + self.parameters.refractory_period_ms;
            if !refractory_until_ms.is_finite()
                || (self.parameters.refractory_period_ms > 0.0
                    && refractory_until_ms <= step_end_ms)
            {
                return Err(NeuronError::NumericalOverflow {
                    operation: "representing refractory deadline at f64 resolution",
                });
            }

            next_state.membrane_potential_mv = self.parameters.reset_potential_mv;
            next_state.spike_count = next_spike_count;
            next_state.refractory_until_ms = if self.parameters.refractory_period_ms > 0.0 {
                Some(refractory_until_ms)
            } else {
                None
            };
            emitted_spike = Some(SpikeEvent {
                timestamp_ms: step_end_ms,
            });
        } else {
            next_state.membrane_potential_mv = integrated_voltage_mv;
            next_state.refractory_until_ms = self
                .state
                .refractory_until_ms
                .filter(|deadline_ms| step_end_ms < *deadline_ms);
        }

        let report = NeuronStep {
            time_ms: step_end_ms,
            membrane_potential_mv: next_state.membrane_potential_mv,
            spike: emitted_spike,
            refractory_until_ms: next_state.refractory_until_ms,
        };

        Ok((next_state, report))
    }
}

impl NeuronModel for LifNeuron {
    fn step(&mut self, input_current_na: f64) -> Result<NeuronStep, NeuronError> {
        // Compute the entire transition before mutating state. Errors are
        // therefore transactional at the individual-step boundary.
        let (next_state, report) = self.calculate_step(input_current_na)?;
        self.state = next_state;
        Ok(report)
    }

    fn state(&self) -> NeuronState {
        self.state
    }

    fn reset(&mut self, initial_voltage_mv: f64, start_time_ms: f64) -> Result<(), NeuronError> {
        validate_initial_state(self.parameters, initial_voltage_mv, start_time_ms)?;
        self.state = NeuronState {
            membrane_potential_mv: initial_voltage_mv,
            simulation_time_ms: start_time_ms,
            refractory_until_ms: None,
            spike_count: 0,
        };
        Ok(())
    }

    fn descriptor(&self) -> NeuronModelDescriptor {
        NeuronModelDescriptor {
            model_id: "neuralcore.lif",
            version: "0.1.0",
        }
    }
}

fn validate_initial_state(
    parameters: LifParameters,
    initial_voltage_mv: f64,
    start_time_ms: f64,
) -> Result<(), NeuronError> {
    if !initial_voltage_mv.is_finite() {
        return Err(NeuronError::InvalidInitialState {
            reason: "initial voltage must be finite",
        });
    }
    if initial_voltage_mv >= parameters.threshold_potential_mv {
        return Err(NeuronError::InvalidInitialState {
            reason: "initial voltage must be below threshold",
        });
    }
    if !start_time_ms.is_finite() || start_time_ms < 0.0 {
        return Err(NeuronError::InvalidInitialState {
            reason: "start time must be finite and non-negative",
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::contracts::NeuronModel;

    fn canonical_parameters() -> LifParameters {
        LifParameters {
            dt_ms: 1.0,
            tau_m_ms: 10.0,
            resting_potential_mv: -65.0,
            reset_potential_mv: -65.0,
            threshold_potential_mv: -50.0,
            membrane_resistance_mohm: 100.0,
            refractory_period_ms: 2.0,
        }
    }

    fn neuron() -> LifNeuron {
        LifNeuron::new(canonical_parameters(), -65.0, 0.0).expect("valid LIF neuron")
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() <= 1.0e-5,
            "actual {actual:.15}, expected {expected:.15}"
        );
    }

    #[test]
    fn resting_voltage_remains_at_equilibrium() {
        let mut model = neuron();
        let report = model.step(0.0).expect("valid step");
        assert_close(report.membrane_potential_mv, -65.0);
        assert_eq!(report.spike, None);
    }

    #[test]
    fn passive_leak_matches_analytic_reference() {
        let mut model =
            LifNeuron::new(canonical_parameters(), -52.0, 0.0).expect("valid LIF neuron");
        let report = model.step(0.0).expect("valid step");
        assert_close(report.membrane_potential_mv, -53.237113565532525);
    }

    #[test]
    fn subthreshold_current_matches_analytic_reference() {
        let mut model = neuron();
        let report = model.step(0.05).expect("valid step");
        assert_close(report.membrane_potential_mv, -64.5241870901798);
        assert_eq!(report.spike, None);
    }

    #[test]
    fn negative_current_hyperpolarizes_membrane() {
        let mut model = neuron();
        let report = model.step(-0.05).expect("valid step");
        assert_close(report.membrane_potential_mv, -65.4758129098202);
        assert_eq!(report.spike, None);
    }

    #[test]
    fn accumulated_current_spikes_at_frozen_step_endpoint() {
        let mut model = neuron();
        let first = model.step(0.2).expect("first constant-current step");
        assert_close(first.membrane_potential_mv, -63.09674836071919);
        assert_eq!(first.spike, None);

        let mut thirteenth = first;
        for _ in 1..13 {
            thirteenth = model.step(0.2).expect("subthreshold accumulation step");
            assert_eq!(thirteenth.spike, None);
        }
        assert_close(thirteenth.membrane_potential_mv, -50.45063586068025);

        let report = model.step(0.2).expect("threshold crossing");
        assert_eq!(report.spike, Some(SpikeEvent { timestamp_ms: 14.0 }));
        assert_close(report.membrane_potential_mv, -65.0);
        assert_eq!(report.refractory_until_ms, Some(16.0));
    }

    #[test]
    fn threshold_boundary_pair_is_stable_on_both_sides() {
        let mut below = neuron();
        let below_report = below.step(1.57624).expect("below-threshold step");
        assert_close(below_report.membrane_potential_mv, -50.00009318050009);
        assert_eq!(below_report.spike, None);

        let mut above = neuron();
        let above_report = above.step(1.57625).expect("above-threshold step");
        assert_close(above_report.membrane_potential_mv, -65.0);
        assert_eq!(above_report.spike, Some(SpikeEvent { timestamp_ms: 1.0 }));
    }

    #[test]
    fn refractory_period_holds_reset_then_resumes_integration() {
        let mut model = neuron();
        let first = model.step(2.0).expect("first spike");
        assert_eq!(first.spike.unwrap().timestamp_ms, 1.0);

        for expected_time in [2.0, 3.0] {
            let report = model.step(2.0).expect("refractory step");
            assert_eq!(report.time_ms, expected_time);
            assert_close(report.membrane_potential_mv, -65.0);
            assert_eq!(report.spike, None);
        }

        let resumed = model.step(2.0).expect("active step");
        assert_eq!(resumed.spike.unwrap().timestamp_ms, 4.0);
    }

    #[test]
    fn partial_refractory_step_integrates_only_active_remainder() {
        let mut model = neuron();
        let first = model.step(2.0).expect("first spike");
        assert_eq!(first.spike.unwrap().timestamp_ms, 1.0);

        // Move the deadline to 2.5 ms to exercise a half-step active interval.
        model.state.refractory_until_ms = Some(2.5);
        model.state.simulation_time_ms = 2.0;
        let report = model.step(2.0).expect("partial refractory step");
        assert_close(report.membrane_potential_mv, -55.245884900142805);
        assert_eq!(report.spike, None);
    }

    #[test]
    fn zero_refractory_allows_at_most_one_spike_per_step() {
        let mut parameters = canonical_parameters();
        parameters.refractory_period_ms = 0.0;
        let mut model = LifNeuron::new(parameters, -65.0, 0.0).expect("valid LIF neuron");
        for expected_time in [1.0, 2.0] {
            let report = model.step(2.0).expect("high-current step");
            assert_eq!(report.spike.unwrap().timestamp_ms, expected_time);
        }
    }

    #[test]
    fn non_finite_input_is_transactional() {
        let mut model = neuron();
        let before = model.state();
        for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            assert_eq!(model.step(invalid), Err(NeuronError::NonFiniteInput));
            assert_eq!(model.state(), before);
        }
    }

    #[test]
    fn overflowing_input_is_transactional() {
        let mut model = neuron();
        let before = model.state();
        assert!(matches!(
            model.step(f64::MAX),
            Err(NeuronError::NumericalOverflow { .. })
        ));
        assert_eq!(model.state(), before);
    }

    #[test]
    fn time_overflow_is_transactional() {
        let mut parameters = canonical_parameters();
        parameters.dt_ms = f64::MAX * 0.5;
        let mut model = LifNeuron::new(parameters, -65.0, f64::MAX * 0.75)
            .expect("finite initial state and parameters");
        let before = model.state();
        assert!(matches!(
            model.step(0.0),
            Err(NeuronError::NumericalOverflow { .. })
        ));
        assert_eq!(model.state(), before);
    }

    #[test]
    fn time_step_below_f64_resolution_is_transactional() {
        let mut model = LifNeuron::new(canonical_parameters(), -65.0, 1.0e300)
            .expect("finite initial state and parameters");
        let before = model.state();
        assert!(matches!(
            model.step(0.0),
            Err(NeuronError::NumericalOverflow { .. })
        ));
        assert_eq!(model.state(), before);
    }

    #[test]
    fn positive_refractory_below_f64_resolution_is_transactional() {
        let mut parameters = canonical_parameters();
        parameters.dt_ms = 2.0;
        parameters.refractory_period_ms = 0.25;
        let mut model =
            LifNeuron::new(parameters, -65.0, 1.0e16).expect("finite initial state and parameters");
        let before = model.state();
        assert!(matches!(
            model.step(2.0),
            Err(NeuronError::NumericalOverflow { .. })
        ));
        assert_eq!(model.state(), before);
    }

    #[test]
    fn refractory_deadline_overflow_is_transactional() {
        let mut parameters = canonical_parameters();
        parameters.dt_ms = f64::MAX * 0.25;
        parameters.refractory_period_ms = f64::MAX * 0.5;
        let mut model = LifNeuron::new(parameters, -65.0, f64::MAX * 0.5)
            .expect("finite initial state and parameters");
        let before = model.state();
        assert!(matches!(
            model.step(0.2),
            Err(NeuronError::NumericalOverflow { .. })
        ));
        assert_eq!(model.state(), before);
    }

    #[test]
    fn reset_clears_spike_and_refractory_state() {
        let mut model = neuron();
        let _ = model.step(2.0).expect("spike");
        assert_eq!(model.state().spike_count, 1);

        model.reset(-60.0, 25.0).expect("valid reset");
        assert_eq!(
            model.state(),
            NeuronState {
                membrane_potential_mv: -60.0,
                simulation_time_ms: 25.0,
                refractory_until_ms: None,
                spike_count: 0,
            }
        );
    }

    #[test]
    fn time_step_below_equal_and_above_tau_matches_reference() {
        let mut equal_parameters = canonical_parameters();
        equal_parameters.dt_ms = 10.0;
        let mut equal = LifNeuron::new(equal_parameters, -65.0, 0.0).expect("valid model");
        let equal_report = equal.step(0.2).expect("tau-sized step");
        assert_close(equal_report.membrane_potential_mv, -52.35758882342885);
        assert_eq!(equal_report.spike, None);

        let mut larger_parameters = canonical_parameters();
        larger_parameters.dt_ms = 20.0;
        let mut larger = LifNeuron::new(larger_parameters, -65.0, 0.0).expect("valid model");
        let larger_report = larger.step(0.2).expect("larger-than-tau step");
        assert_eq!(larger_report.spike.unwrap().timestamp_ms, 20.0);
        assert_close(larger_report.membrane_potential_mv, -65.0);
    }

    #[test]
    fn every_numeric_parameter_rejects_non_finite_values() {
        for parameter_index in 0..7 {
            for invalid in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
                let mut parameters = canonical_parameters();
                match parameter_index {
                    0 => parameters.dt_ms = invalid,
                    1 => parameters.tau_m_ms = invalid,
                    2 => parameters.resting_potential_mv = invalid,
                    3 => parameters.reset_potential_mv = invalid,
                    4 => parameters.threshold_potential_mv = invalid,
                    5 => parameters.membrane_resistance_mohm = invalid,
                    6 => parameters.refractory_period_ms = invalid,
                    _ => unreachable!(),
                }
                assert!(
                    matches!(
                        LifNeuron::new(parameters, -65.0, 0.0),
                        Err(NeuronError::InvalidParameter { .. })
                    ),
                    "parameter index {parameter_index} accepted {invalid}"
                );
            }
        }
    }

    #[test]
    fn invalid_reset_is_transactional() {
        let mut model = neuron();
        let before = model.state();
        assert!(matches!(
            model.reset(-50.0, 10.0),
            Err(NeuronError::InvalidInitialState { .. })
        ));
        assert_eq!(model.state(), before);
    }

    #[test]
    fn spike_counter_overflow_is_transactional() {
        let mut model = neuron();
        model.state.spike_count = u64::MAX;
        let before = model.state();
        assert_eq!(model.step(2.0), Err(NeuronError::SpikeCountOverflow));
        assert_eq!(model.state(), before);
    }

    #[test]
    fn non_positive_time_constant_resistance_and_negative_refractory_are_rejected() {
        let mut parameters = canonical_parameters();
        parameters.tau_m_ms = 0.0;
        assert!(matches!(
            LifNeuron::new(parameters, -65.0, 0.0),
            Err(NeuronError::InvalidParameter {
                name: "tau_m_ms",
                ..
            })
        ));

        let mut parameters = canonical_parameters();
        parameters.membrane_resistance_mohm = 0.0;
        assert!(matches!(
            LifNeuron::new(parameters, -65.0, 0.0),
            Err(NeuronError::InvalidParameter {
                name: "membrane_resistance_mohm",
                ..
            })
        ));

        let mut parameters = canonical_parameters();
        parameters.refractory_period_ms = -1.0;
        assert!(matches!(
            LifNeuron::new(parameters, -65.0, 0.0),
            Err(NeuronError::InvalidParameter {
                name: "refractory_period_ms",
                ..
            })
        ));
    }

    #[test]
    fn threshold_must_exceed_resting_and_reset_potentials() {
        let mut parameters = canonical_parameters();
        parameters.threshold_potential_mv = -65.0;
        assert!(matches!(
            LifNeuron::new(parameters, -70.0, 0.0),
            Err(NeuronError::InvalidParameter {
                name: "threshold_potential_mv",
                ..
            })
        ));

        let mut parameters = canonical_parameters();
        parameters.reset_potential_mv = -49.0;
        assert!(matches!(
            LifNeuron::new(parameters, -65.0, 0.0),
            Err(NeuronError::InvalidParameter {
                name: "threshold_potential_mv",
                ..
            })
        ));
    }

    #[test]
    fn snapshot_restore_rejects_non_finite_dynamic_state() {
        let baseline = neuron();

        let mut invalid_voltage = baseline.state();
        invalid_voltage.membrane_potential_mv = f64::NAN;
        assert!(matches!(
            LifNeuron::from_snapshot_state(canonical_parameters(), invalid_voltage),
            Err(NeuronError::InvalidInitialState { .. })
        ));

        let mut invalid_time = baseline.state();
        invalid_time.simulation_time_ms = f64::INFINITY;
        assert!(matches!(
            LifNeuron::from_snapshot_state(canonical_parameters(), invalid_time),
            Err(NeuronError::InvalidInitialState { .. })
        ));

        let mut invalid_refractory_deadline = baseline.state();
        invalid_refractory_deadline.refractory_until_ms = Some(f64::INFINITY);
        assert!(matches!(
            LifNeuron::from_snapshot_state(canonical_parameters(), invalid_refractory_deadline),
            Err(NeuronError::InvalidInitialState { .. })
        ));
    }

    #[test]
    fn non_finite_initial_voltage_and_time_are_rejected() {
        assert!(matches!(
            LifNeuron::new(canonical_parameters(), f64::NAN, 0.0),
            Err(NeuronError::InvalidInitialState { .. })
        ));
        assert!(matches!(
            LifNeuron::new(canonical_parameters(), -65.0, f64::INFINITY),
            Err(NeuronError::InvalidInitialState { .. })
        ));
    }

    #[test]
    fn negative_initial_time_is_rejected() {
        assert!(matches!(
            LifNeuron::new(canonical_parameters(), -65.0, -1.0),
            Err(NeuronError::InvalidInitialState { .. })
        ));
    }

    #[test]
    fn invalid_parameters_are_rejected() {
        let mut parameters = canonical_parameters();
        parameters.dt_ms = 0.0;
        assert!(matches!(
            LifNeuron::new(parameters, -65.0, 0.0),
            Err(NeuronError::InvalidParameter { name: "dt_ms", .. })
        ));
    }

    #[test]
    fn initial_voltage_at_threshold_is_rejected() {
        assert!(matches!(
            LifNeuron::new(canonical_parameters(), -50.0, 0.0),
            Err(NeuronError::InvalidInitialState { .. })
        ));
    }
}
