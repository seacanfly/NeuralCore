use neuralcore::{
    HebbianConfig, HebbianEngine, HebbianError, HebbianUpdateReason, SimStep, SparseGraph,
    SynapsePolarity,
};

fn config() -> HebbianConfig {
    HebbianConfig {
        eta: 0.25,
        w_max_na: 1.0,
    }
}

fn one_edge(
    polarity: SynapsePolarity,
    weight: f64,
) -> (
    SparseGraph,
    neuralcore::NeuronId,
    neuralcore::NeuronId,
    neuralcore::SynapseId,
) {
    let mut graph = SparseGraph::new();
    let source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let edge = graph
        .add_synapse(source, target, polarity, weight, 1)
        .unwrap();
    (graph, source, target, edge)
}

fn tick(
    engine: &mut HebbianEngine,
    graph: &mut SparseGraph,
    spikes: &[neuralcore::NeuronId],
) -> neuralcore::HebbianStepReport {
    let step = graph.current_step();
    for spike in spikes {
        graph.schedule_spike(*spike, step).unwrap();
    }
    let report = engine.process_step(graph, step, spikes).unwrap();
    graph.drain_due(step.checked_add(1).unwrap()).unwrap();
    report
}

fn close(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() <= 1e-12,
        "actual={actual:.17}, expected={expected:.17}"
    );
}

#[test]
fn hebbian_001_validates_finite_config_and_parameter_boundaries() {
    assert!(HebbianEngine::new(config()).is_ok());

    for invalid in [
        HebbianConfig {
            eta: f64::NAN,
            ..config()
        },
        HebbianConfig {
            eta: f64::INFINITY,
            ..config()
        },
        HebbianConfig {
            eta: 0.0,
            ..config()
        },
        HebbianConfig {
            eta: 1.000_001,
            ..config()
        },
        HebbianConfig {
            w_max_na: f64::NAN,
            ..config()
        },
        HebbianConfig {
            w_max_na: f64::INFINITY,
            ..config()
        },
        HebbianConfig {
            w_max_na: 0.0,
            ..config()
        },
        HebbianConfig {
            w_max_na: -1.0,
            ..config()
        },
    ] {
        assert!(matches!(
            HebbianEngine::new(invalid),
            Err(HebbianError::InvalidConfig)
        ));
    }
}

#[test]
fn hebbian_002_same_step_coactivity_potentiates_existing_excitatory_edge() {
    let (mut graph, source, target, edge) =
        one_edge(SynapsePolarity::Excitatory, 0.5);
    let mut engine = HebbianEngine::new(config()).unwrap();

    let report = tick(&mut engine, &mut graph, &[target, source]);

    close(graph.synapse(edge).unwrap().weight_na, 0.625);
    assert!(report.enabled);
    assert_eq!(report.spike_count, 2);
    assert_eq!(report.visited_incoming_excitatory_count, 1);
    assert_eq!(report.potentiated_count, 1);
    assert_eq!(report.depressed_count, 0);
    assert_eq!(report.weight_updates.len(), 1);
    assert_eq!(
        report.weight_updates[0].reason,
        HebbianUpdateReason::CoActivityPotentiation
    );
    close(report.weight_updates[0].old_weight_na, 0.5);
    close(report.weight_updates[0].new_weight_na, 0.625);
    close(report.weight_updates[0].delta_na, 0.125);
}

#[test]
fn hebbian_003_source_only_is_noop_but_target_only_depresses_incoming_weight() {
    let (mut graph, source, target, edge) =
        one_edge(SynapsePolarity::Excitatory, 0.5);
    let unrelated = graph.add_neuron().unwrap();
    let mut engine = HebbianEngine::new(config()).unwrap();

    let source_only = tick(&mut engine, &mut graph, &[source]);
    close(graph.synapse(edge).unwrap().weight_na, 0.5);
    assert_eq!(source_only.visited_incoming_excitatory_count, 0);
    assert!(source_only.weight_updates.is_empty());

    let target_only = tick(&mut engine, &mut graph, &[target]);
    close(graph.synapse(edge).unwrap().weight_na, 0.375);
    assert_eq!(target_only.visited_incoming_excitatory_count, 1);
    assert_eq!(target_only.potentiated_count, 0);
    assert_eq!(target_only.depressed_count, 1);
    assert_eq!(
        target_only.weight_updates[0].reason,
        HebbianUpdateReason::PostOnlyDepression
    );
    close(target_only.weight_updates[0].new_weight_na, 0.375);

    let unrelated_only = tick(&mut engine, &mut graph, &[unrelated]);
    close(graph.synapse(edge).unwrap().weight_na, 0.375);
    assert_eq!(unrelated_only.visited_incoming_excitatory_count, 0);
    assert!(unrelated_only.weight_updates.is_empty());

    let empty = tick(&mut engine, &mut graph, &[]);
    close(graph.synapse(edge).unwrap().weight_na, 0.375);
    assert_eq!(empty.spike_count, 0);
    assert!(empty.weight_updates.is_empty());
}

// Keep the type imported while the initial red tests establish the public
// error contract used by subsequent HB vectors.
const _: Option<SimStep> = None;
