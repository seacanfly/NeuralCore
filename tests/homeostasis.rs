use neuralcore::{
    HomeostasisConfig, HomeostasisEngine, HomeostasisError, HomeostasisUpdateReason,
    LearningEventLogConfig, SimStep, SparseGraph, SynapsePolarity,
};

fn valid() -> HomeostasisConfig {
    HomeostasisConfig::default()
}

#[test]
fn hc_001_rejects_invalid_homeostasis_and_log_configuration() {
    assert!(valid().validate().is_ok());
    assert!(LearningEventLogConfig::default().validate().is_ok());
    assert!(LearningEventLogConfig::new(1).is_ok());
    assert!(LearningEventLogConfig::new(1_000_000).is_ok());

    let invalid_homeostasis = [
        HomeostasisConfig {
            target_rate_per_step: f64::NAN,
            ..valid()
        },
        HomeostasisConfig {
            target_rate_per_step: f64::INFINITY,
            ..valid()
        },
        HomeostasisConfig {
            target_rate_per_step: -f64::EPSILON,
            ..valid()
        },
        HomeostasisConfig {
            target_rate_per_step: 1.0 + f64::EPSILON,
            ..valid()
        },
        HomeostasisConfig {
            gain: f64::NAN,
            ..valid()
        },
        HomeostasisConfig {
            gain: f64::INFINITY,
            ..valid()
        },
        HomeostasisConfig {
            gain: 0.0,
            ..valid()
        },
        HomeostasisConfig {
            gain: 1.0 + f64::EPSILON,
            ..valid()
        },
        HomeostasisConfig {
            factor_min: f64::NAN,
            ..valid()
        },
        HomeostasisConfig {
            factor_min: f64::INFINITY,
            ..valid()
        },
        HomeostasisConfig {
            factor_min: 0.0,
            ..valid()
        },
        HomeostasisConfig {
            factor_min: 1.0 + f64::EPSILON,
            ..valid()
        },
        HomeostasisConfig {
            factor_max: f64::NAN,
            ..valid()
        },
        HomeostasisConfig {
            factor_max: f64::INFINITY,
            ..valid()
        },
        HomeostasisConfig {
            factor_max: 1.0 - f64::EPSILON,
            ..valid()
        },
        HomeostasisConfig {
            factor_min: 1.1,
            factor_max: 1.0,
            ..valid()
        },
        HomeostasisConfig {
            weight_min_na: f64::NAN,
            ..valid()
        },
        HomeostasisConfig {
            weight_min_na: f64::INFINITY,
            ..valid()
        },
        HomeostasisConfig {
            weight_min_na: -f64::EPSILON,
            ..valid()
        },
        HomeostasisConfig {
            weight_max_na: f64::NAN,
            ..valid()
        },
        HomeostasisConfig {
            weight_max_na: f64::INFINITY,
            ..valid()
        },
        HomeostasisConfig {
            weight_max_na: 0.0,
            ..valid()
        },
        HomeostasisConfig {
            weight_min_na: 2.0,
            weight_max_na: 1.0,
            ..valid()
        },
    ];

    for config in invalid_homeostasis {
        assert_eq!(config.validate(), Err(HomeostasisError::InvalidConfig));
    }

    for capacity in [0, 1_000_001, usize::MAX] {
        assert_eq!(
            LearningEventLogConfig::new(capacity),
            Err(HomeostasisError::InvalidEventLogCapacity)
        );
    }
}

fn graph_with_edge(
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

fn process(
    engine: &mut HomeostasisEngine,
    graph: &mut SparseGraph,
    spikes: &[neuralcore::NeuronId],
) -> neuralcore::HomeostasisStepReport {
    let step = graph.current_step();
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
fn hc_002_scales_zero_activity_population_to_1_10() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for _ in 0..9 {
        let report = process(&mut engine, &mut graph, &[]);
        assert!(!report.window_completed);
        assert!(report.weight_updates.is_empty());
    }
    let report = process(&mut engine, &mut graph, &[]);
    assert!(report.window_completed);
    assert_eq!(report.processed_calls_in_window, 0);
    close(graph.synapse(edge).unwrap().weight_na, 1.1);
    assert_eq!(report.weight_updates.len(), 1);
    assert_eq!(
        report.weight_updates[0].reason,
        HomeostasisUpdateReason::BelowTargetPotentiation
    );
}

#[test]
fn hc_003_scales_one_spike_population_to_1_05() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for index in 0..10 {
        process(
            &mut engine,
            &mut graph,
            if index == 4 { &[target] } else { &[] },
        );
    }
    close(graph.synapse(edge).unwrap().weight_na, 1.05);
    assert_eq!(engine.spike_count(target), Some(0));
}

#[test]
fn hc_004_preserves_target_rate_as_exact_noop() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for index in 0..10 {
        process(
            &mut engine,
            &mut graph,
            if index < 2 { &[target] } else { &[] },
        );
    }
    close(graph.synapse(edge).unwrap().weight_na, 1.0);
    assert_eq!(engine.spike_count(target), Some(0));
}

#[test]
fn hc_005_scales_three_spike_population_to_0_95() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for index in 0..10 {
        process(
            &mut engine,
            &mut graph,
            if index < 3 { &[target] } else { &[] },
        );
    }
    close(graph.synapse(edge).unwrap().weight_na, 0.95);
    assert_eq!(engine.spike_count(target), Some(0));
}

#[test]
fn hc_006_scales_maximum_activity_population_to_0_60() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for _ in 0..10 {
        process(&mut engine, &mut graph, &[target]);
    }
    close(graph.synapse(edge).unwrap().weight_na, 0.6);
}

#[test]
fn hc_007_clamps_homeostasis_weight_at_upper_bound() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.95);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for _ in 0..10 {
        process(&mut engine, &mut graph, &[]);
    }
    close(graph.synapse(edge).unwrap().weight_na, 2.0);
}

#[test]
fn hc_008_scales_excitatory_but_not_inhibitory_incoming_edges() {
    let mut graph = SparseGraph::new();
    let excitatory_source = graph.add_neuron().unwrap();
    let inhibitory_source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let excitatory = graph
        .add_synapse(
            excitatory_source,
            target,
            SynapsePolarity::Excitatory,
            1.0,
            1,
        )
        .unwrap();
    let inhibitory = graph
        .add_synapse(
            inhibitory_source,
            target,
            SynapsePolarity::Inhibitory,
            1.0,
            1,
        )
        .unwrap();
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for _ in 0..10 {
        process(&mut engine, &mut graph, &[]);
    }
    close(graph.synapse(excitatory).unwrap().weight_na, 1.1);
    close(graph.synapse(inhibitory).unwrap().weight_na, 1.0);
}

#[test]
fn hc_009_defers_homeostasis_until_tenth_successful_call() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for _ in 0..9 {
        let report = process(&mut engine, &mut graph, &[]);
        assert!(!report.window_completed);
        assert!(report.weight_updates.is_empty());
        close(graph.synapse(edge).unwrap().weight_na, 1.0);
    }
    let report = process(&mut engine, &mut graph, &[]);
    assert!(report.window_completed);
    close(graph.synapse(edge).unwrap().weight_na, 1.1);
}

#[test]
fn hc_010_resets_window_counters_between_consecutive_windows() {
    let (mut graph, _, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    for _ in 0..10 {
        process(&mut engine, &mut graph, &[]);
    }
    close(graph.synapse(edge).unwrap().weight_na, 1.1);
    for index in 0..10 {
        let report = process(
            &mut engine,
            &mut graph,
            if index < 2 { &[target] } else { &[] },
        );
        if index == 9 {
            assert!(report.window_completed);
            assert!(report.weight_updates.is_empty());
        }
    }
    close(graph.synapse(edge).unwrap().weight_na, 1.1);
    assert_eq!(engine.processed_calls_in_window(), 0);
    assert_eq!(engine.spike_count(target), Some(0));
}

#[test]
fn hc_011_rejects_empty_duplicate_and_stale_population_ids() {
    let mut graph = SparseGraph::new();
    let live = graph.add_neuron().unwrap();
    assert!(matches!(
        HomeostasisEngine::new(valid(), vec![], &graph),
        Err(HomeostasisError::InvalidPopulation)
    ));
    assert!(matches!(
        HomeostasisEngine::new(valid(), vec![live, live], &graph),
        Err(HomeostasisError::InvalidPopulation)
    ));
    let stale = graph.add_neuron().unwrap();
    graph.remove_neuron(stale).unwrap();
    assert!(matches!(
        HomeostasisEngine::new(valid(), vec![stale], &graph),
        Err(HomeostasisError::Graph(_))
    ));
}

#[test]
fn hc_012_rejects_duplicate_stale_spikes_and_invalid_steps_atomically() {
    let (mut graph, source, target, edge) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    let mut engine = HomeostasisEngine::new(valid(), vec![target], &graph).unwrap();
    assert!(matches!(
        engine.process_step(&mut graph, SimStep::new(1), &[]),
        Err(HomeostasisError::StepMismatch { .. })
    ));
    assert_eq!(engine.processed_calls_in_window(), 0);
    assert_eq!(engine.last_processed_step(), None);

    assert!(matches!(
        engine.process_step(&mut graph, SimStep::ZERO, &[source, source]),
        Err(HomeostasisError::DuplicateSpike(_))
    ));
    assert_eq!(engine.processed_calls_in_window(), 0);

    let stale = graph.add_neuron().unwrap();
    graph.remove_neuron(stale).unwrap();
    assert!(matches!(
        engine.process_step(&mut graph, SimStep::ZERO, &[stale]),
        Err(HomeostasisError::Graph(_))
    ));
    assert_eq!(engine.processed_calls_in_window(), 0);

    process(&mut engine, &mut graph, &[]);
    graph.drain_due(SimStep::new(2)).unwrap();
    assert!(matches!(
        engine.process_step(&mut graph, SimStep::new(2), &[]),
        Err(HomeostasisError::StepNotContiguous { .. })
    ));
    assert_eq!(engine.processed_calls_in_window(), 1);
    assert_eq!(engine.last_processed_step(), Some(SimStep::ZERO));
    close(graph.synapse(edge).unwrap().weight_na, 1.0);

    let (mut other_graph, _, _, _) = graph_with_edge(SynapsePolarity::Excitatory, 1.0);
    assert!(matches!(
        engine.process_step(&mut other_graph, SimStep::ZERO, &[]),
        Err(HomeostasisError::GraphIdentityMismatch)
    ));
    assert_eq!(engine.processed_calls_in_window(), 1);
}
