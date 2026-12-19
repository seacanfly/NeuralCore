use neuralcore::{
    BatchError, LifNeuron, LifParameters, NeuronError, NeuronModel, NeuronModelDescriptor,
    NeuronState, NeuronStep, SpikeEvent, run_sequence,
};

fn parameters() -> LifParameters {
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

fn lif() -> LifNeuron {
    LifNeuron::new(parameters(), -65.0, 0.0).expect("valid LIF model")
}

#[derive(Debug)]
struct FakeNeuron {
    state: NeuronState,
}

impl FakeNeuron {
    fn new() -> Self {
        Self {
            state: NeuronState {
                membrane_potential_mv: 0.0,
                simulation_time_ms: 0.0,
                refractory_until_ms: None,
                spike_count: 0,
            },
        }
    }
}

impl NeuronModel for FakeNeuron {
    fn step(&mut self, input_current_na: f64) -> Result<NeuronStep, NeuronError> {
        if !input_current_na.is_finite() {
            return Err(NeuronError::NonFiniteInput);
        }
        let next_time = self.state.simulation_time_ms + 1.0;
        let next_voltage = self.state.membrane_potential_mv + input_current_na;
        if !next_time.is_finite() || !next_voltage.is_finite() {
            return Err(NeuronError::NumericalOverflow {
                operation: "fake neuron integration",
            });
        }
        self.state.simulation_time_ms = next_time;
        self.state.membrane_potential_mv = next_voltage;
        Ok(NeuronStep {
            time_ms: next_time,
            membrane_potential_mv: next_voltage,
            spike: None,
            refractory_until_ms: None,
        })
    }

    fn state(&self) -> NeuronState {
        self.state
    }

    fn reset(
        &mut self,
        initial_voltage_mv: f64,
        start_time_ms: f64,
    ) -> Result<(), NeuronError> {
        if !initial_voltage_mv.is_finite() || !start_time_ms.is_finite() || start_time_ms < 0.0 {
            return Err(NeuronError::InvalidInitialState {
                reason: "fake neuron reset values must be finite and time non-negative",
            });
        }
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
            model_id: "test.fake",
            version: "1.0.0",
        }
    }
}

#[test]
fn generic_runner_accepts_a_non_lif_model() {
    let mut fake = FakeNeuron::new();
    let reports = run_sequence(&mut fake, &[1.0, 2.0, -0.5]).expect("fake sequence");
    assert_eq!(reports.len(), 3);
    assert_eq!(fake.state().simulation_time_ms, 3.0);
    assert_eq!(fake.state().membrane_potential_mv, 2.5);
    assert_eq!(fake.descriptor().model_id, "test.fake");
}

#[test]
fn generic_runner_accepts_a_trait_object() {
    let mut model: Box<dyn NeuronModel> = Box::new(lif());
    let reports = run_sequence(model.as_mut(), &[0.05, 0.05]).expect("trait object sequence");
    assert_eq!(reports.len(), 2);
    assert_eq!(model.state().simulation_time_ms, 2.0);
}

#[test]
fn batch_failure_reports_index_and_preserves_only_prior_progress() {
    let mut model = lif();
    let error = run_sequence(&mut model, &[0.05, f64::NAN, 0.05]).expect_err("NaN must fail");

    assert_eq!(error.failed_step_index, 1);
    assert_eq!(error.source, NeuronError::NonFiniteInput);
    assert_eq!(error.completed_steps.len(), 1);
    assert_eq!(model.state().simulation_time_ms, 1.0);
    assert_eq!(
        model.state().membrane_potential_mv,
        error.completed_steps[0].membrane_potential_mv
    );
}

#[test]
fn batch_results_match_equivalent_single_steps() {
    let inputs = [0.05, -0.05, 0.1, 0.0];
    let mut batch_model = lif();
    let batch = run_sequence(&mut batch_model, &inputs).expect("batch run");

    let mut single_model = lif();
    let single: Vec<NeuronStep> = inputs
        .iter()
        .copied()
        .map(|input| single_model.step(input).expect("single step"))
        .collect();

    assert_eq!(batch, single);
    assert_eq!(batch_model.state(), single_model.state());
}

#[test]
fn identical_sequences_are_deterministic_for_one_hundred_runs() {
    let inputs = [0.2; 14];
    let mut reference_model = lif();
    let reference = run_sequence(&mut reference_model, &inputs).expect("reference run");
    let reference_state = reference_model.state();

    for _ in 0..100 {
        let mut model = lif();
        let reports = run_sequence(&mut model, &inputs).expect("repeat run");
        assert_eq!(reports, reference);
        assert_eq!(model.state(), reference_state);
    }

    assert_eq!(
        reference.last().and_then(|step| step.spike),
        Some(SpikeEvent {
            timestamp_ms: 14.0
        })
    );
}

#[test]
fn reset_clears_refractory_and_spike_counter_through_trait() {
    let mut model = lif();
    let _ = model.step(2.0).expect("spike");
    assert_eq!(model.state().spike_count, 1);
    model.reset(-60.0, 10.0).expect("reset");
    assert_eq!(model.state().spike_count, 0);
    assert_eq!(model.state().refractory_until_ms, None);
    assert_eq!(model.state().simulation_time_ms, 10.0);
}
