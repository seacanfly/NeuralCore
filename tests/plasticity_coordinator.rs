use neuralcore::{
    HebbianConfig, HebbianEngine, HomeostasisConfig, HomeostasisEngine, LearningEvent,
    LearningEventLog, LearningEventLogError, LearningEventLogSnapshot, LearningEventReason,
    HebbianEngineSnapshot, HomeostasisEngineSnapshot, HomeostasisSpikeCountSnapshot,
    LearningRule, PlasticityCoordinator, PlasticityCoordinatorError, PlasticityMode,
    PlasticityCoordinatorSnapshot, SimStep, SparseGraph, StdpConfig, StdpEngine,
    StdpEngineSnapshot, StdpTraceSnapshot, SynapsePolarity, STDP_SNAPSHOT_SCHEMA_VERSION,
    PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION,
};

fn stdp() -> StdpEngine {
    stdp_with_max(2.0)
}

fn stdp_with_max(w_max_na: f64) -> StdpEngine {
    StdpEngine::new(StdpConfig {
        a_plus_na: 0.1,
        a_minus_na: 0.12,
        tau_pre_steps: 20.0,
        tau_post_steps: 25.0,
        w_min_na: 0.0,
        w_max_na,
    })
    .unwrap()
}

fn hebbian(w_max_na: f64) -> HebbianEngine {
    HebbianEngine::new(HebbianConfig {
        eta: 0.25,
        w_max_na,
    })
    .unwrap()
}

fn graph_with_edge(
    weight: f64,
) -> (
    SparseGraph,
    neuralcore::NeuronId,
    neuralcore::NeuronId,
    neuralcore::NeuronId,
    neuralcore::SynapseId,
) {
    let mut graph = SparseGraph::new();
    let source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let population_member = graph.add_neuron().unwrap();
    let edge = graph
        .add_synapse(source, target, SynapsePolarity::Excitatory, weight, 1)
        .unwrap();
    (graph, source, target, population_member, edge)
}

fn tick(
    coordinator: &mut PlasticityCoordinator,
    graph: &mut SparseGraph,
    spikes: &[neuralcore::NeuronId],
) -> Result<neuralcore::PlasticityStepReport, PlasticityCoordinatorError> {
    let step = graph.current_step();
    let report = coordinator.process_step(graph, step, spikes)?;
    graph.drain_due(step.checked_add(1).unwrap()).unwrap();
    Ok(report)
}

fn combined(
    graph: &SparseGraph,
    target: neuralcore::NeuronId,
    hebbian_max: f64,
) -> PlasticityCoordinator {
    PlasticityCoordinator::new(
        PlasticityMode::Combined,
        graph,
        Some(stdp()),
        Some(hebbian(hebbian_max)),
        Some(HomeostasisEngine::new(HomeostasisConfig::default(), vec![target], graph).unwrap()),
        LearningEventLog::default(),
    )
    .unwrap()
}

#[test]
fn coordinator_runs_rules_in_order_and_commits_chained_event_weights() {
    let (mut graph, source, target, population_member, edge) = graph_with_edge(0.5);
    let mut coordinator = combined(&graph, population_member, 2.0);

    let first = tick(&mut coordinator, &mut graph, &[source]).unwrap();
    assert_eq!(first.mode, PlasticityMode::Combined);
    assert!(first.appended_events.is_empty());

    let second = tick(&mut coordinator, &mut graph, &[target]).unwrap();
    assert_eq!(second.appended_events.len(), 2);
    assert_eq!(second.appended_events[0].rule, LearningRule::Stdp);
    assert_eq!(second.appended_events[1].rule, LearningRule::Hebbian);
    assert_eq!(
        second.appended_events[0].synapse_id,
        second.appended_events[1].synapse_id
    );
    assert_eq!(
        second.appended_events[0].new_weight_na,
        second.appended_events[1].old_weight_na
    );
    assert_eq!(coordinator.event_log().events().count(), 2);
    let final_weight = graph.synapse(edge).unwrap().weight_na;
    assert_eq!(final_weight, second.appended_events[1].new_weight_na);
}

#[test]
fn coordinator_rolls_back_earlier_rule_proposals_when_later_rule_rejects() {
    let (mut graph, source, target, population_member, edge) = graph_with_edge(0.6);
    let mut coordinator = combined(&graph, population_member, 2.0);
    graph.remove_neuron(population_member).unwrap();
    let before = graph.synapse(edge).unwrap().weight_na;

    let result = tick(&mut coordinator, &mut graph, &[source, target]);

    assert!(matches!(
        result,
        Err(PlasticityCoordinatorError::Homeostasis(_))
    ));
    assert_eq!(graph.synapse(edge).unwrap().weight_na, before);
    assert_eq!(coordinator.event_log().events().count(), 0);
}

#[test]
fn hc_037_requires_exact_zero_to_wmax_combined_weight_interval() {
    let (graph, _source, _target, population_member, edge) = graph_with_edge(0.5);
    let homeostasis = HomeostasisEngine::new(
        HomeostasisConfig {
            weight_max_na: 3.0,
            ..HomeostasisConfig::default()
        },
        vec![population_member],
        &graph,
    )
    .unwrap();
    let result = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &graph,
        Some(stdp()),
        Some(hebbian(2.0)),
        Some(homeostasis),
        LearningEventLog::default(),
    );
    assert!(matches!(
        result,
        Err(PlasticityCoordinatorError::IncompatibleCombinedBounds)
    ));
    assert_eq!(graph.synapse(edge).unwrap().weight_na, 0.5);

    let homeostasis = HomeostasisEngine::new(
        HomeostasisConfig::default(),
        vec![population_member],
        &graph,
    )
    .unwrap();
    let positive_stdp_min = StdpEngine::new(StdpConfig {
        w_min_na: 0.1,
        ..StdpConfig {
            a_plus_na: 0.1,
            a_minus_na: 0.12,
            tau_pre_steps: 20.0,
            tau_post_steps: 25.0,
            w_min_na: 0.0,
            w_max_na: 2.0,
        }
    })
    .unwrap();
    assert!(matches!(
        PlasticityCoordinator::new(
            PlasticityMode::Combined,
            &graph,
            Some(positive_stdp_min),
            Some(hebbian(2.0)),
            Some(homeostasis),
            LearningEventLog::default(),
        ),
        Err(PlasticityCoordinatorError::IncompatibleCombinedBounds)
    ));

    let positive_homeostasis_min = HomeostasisEngine::new(
        HomeostasisConfig {
            weight_min_na: 0.1,
            ..HomeostasisConfig::default()
        },
        vec![population_member],
        &graph,
    )
    .unwrap();
    assert!(matches!(
        PlasticityCoordinator::new(
            PlasticityMode::Combined,
            &graph,
            Some(stdp()),
            Some(hebbian(2.0)),
            Some(positive_homeostasis_min),
            LearningEventLog::default(),
        ),
        Err(PlasticityCoordinatorError::IncompatibleCombinedBounds)
    ));
}

#[test]
fn hc_029_rejects_incompatible_combined_weight_bounds_before_binding() {
    let (graph, _source, _target, population_member, edge) = graph_with_edge(1.5);
    let homeostasis = HomeostasisEngine::new(
        HomeostasisConfig {
            weight_max_na: 1.0,
            ..HomeostasisConfig::default()
        },
        vec![population_member],
        &graph,
    )
    .unwrap();
    let result = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &graph,
        Some(stdp_with_max(1.0)),
        Some(hebbian(1.0)),
        Some(homeostasis),
        LearningEventLog::default(),
    );
    assert!(matches!(
        result,
        Err(PlasticityCoordinatorError::ExistingWeightOutsideCombinedBounds(id)) if id == edge
    ));
    assert_eq!(graph.synapse(edge).unwrap().weight_na, 1.5);
}

#[test]
fn hc_021_restores_mid_window_and_matches_uninterrupted_execution() {
    let (mut graph_a, source_a, target_a, population_a, edge_a) = graph_with_edge(1.0);
    let (mut graph_b, source_b, target_b, population_b, edge_b) = graph_with_edge(1.0);
    assert_eq!(
        (source_a, target_a, population_a),
        (source_b, target_b, population_b)
    );

    let homeostasis_a = HomeostasisEngine::new(
        HomeostasisConfig::default(),
        vec![source_a, target_a, population_a],
        &graph_a,
    )
    .unwrap();
    let mut uninterrupted = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &graph_a,
        Some(stdp()),
        Some(hebbian(2.0)),
        Some(homeostasis_a),
        LearningEventLog::new(16).unwrap(),
    )
    .unwrap();

    let _ = tick(&mut uninterrupted, &mut graph_a, &[]).unwrap();
    graph_b.drain_due(neuralcore::SimStep::new(1)).unwrap();
    let snapshot = uninterrupted.snapshot();
    let mut resumed = PlasticityCoordinator::restore(snapshot, &graph_b).unwrap();

    let uninterrupted_report = tick(&mut uninterrupted, &mut graph_a, &[source_a]).unwrap();
    let resumed_report = tick(&mut resumed, &mut graph_b, &[source_b]).unwrap();
    assert_eq!(
        uninterrupted_report.appended_events,
        resumed_report.appended_events
    );
    assert_eq!(
        uninterrupted.event_log().snapshot(),
        resumed.event_log().snapshot()
    );
    assert_eq!(
        graph_a.synapse(edge_a).unwrap().weight_na,
        graph_b.synapse(edge_b).unwrap().weight_na
    );
    assert_eq!(uninterrupted.snapshot(), resumed.snapshot());
}

#[test]
fn event_log_sequence_overflow_rolls_back_graph_and_engine_state() {
    let (mut graph, source, target, population_member, edge) = graph_with_edge(0.5);
    let log = LearningEventLog::from_snapshot(LearningEventLogSnapshot {
        capacity: 1,
        next_sequence: u64::MAX,
        dropped_count: u64::MAX - 2,
        events: vec![LearningEvent {
            sequence: u64::MAX - 1,
            step: SimStep::ZERO,
            rule: LearningRule::Stdp,
            synapse_id: edge,
            old_weight_na: 0.5,
            new_weight_na: 0.6,
            reason: LearningEventReason::StdpPotentiation,
        }],
    })
    .unwrap();
    let homeostasis = HomeostasisEngine::new(
        HomeostasisConfig::default(),
        vec![population_member],
        &graph,
    )
    .unwrap();
    let mut coordinator = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &graph,
        Some(stdp()),
        Some(hebbian(2.0)),
        Some(homeostasis),
        log,
    )
    .unwrap();

    let _ = tick(&mut coordinator, &mut graph, &[source]).unwrap();
    let before_weight = graph.synapse(edge).unwrap().weight_na;
    let before_state = coordinator.snapshot();
    let result = tick(&mut coordinator, &mut graph, &[target]);

    assert!(matches!(
        result,
        Err(PlasticityCoordinatorError::EventLog(
            LearningEventLogError::SequenceOverflow
        ))
    ));
    assert_eq!(graph.synapse(edge).unwrap().weight_na, before_weight);
    assert_eq!(coordinator.snapshot(), before_state);
    assert_eq!(graph.current_step(), neuralcore::SimStep::new(1));
}


#[test]
fn hc_013_composes_stdp_hebbian_and_homeostasis_with_frozen_arithmetic() {
    let (mut graph, source, target, _population_member, edge) = graph_with_edge(1.0);
    for next_step in 1..=10 {
        graph.drain_due(SimStep::new(next_step)).unwrap();
    }

    let stdp_config = StdpConfig {
        a_plus_na: 0.1,
        a_minus_na: 0.1,
        tau_pre_steps: 1.0,
        tau_post_steps: 1.0,
        w_min_na: 0.0,
        w_max_na: 2.0,
    };
    let snapshot = PlasticityCoordinatorSnapshot {
        schema_version: PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION,
        mode: PlasticityMode::Combined,
        stdp: Some(StdpEngineSnapshot {
            schema_version: STDP_SNAPSHOT_SCHEMA_VERSION,
            config: stdp_config,
            enabled: true,
            traces_initialized: true,
            last_processed_step: Some(SimStep::new(9)),
            traces: vec![StdpTraceSnapshot {
                synapse_id: edge,
                pre_trace: 1.0,
                post_trace: 0.0,
                last_trace_step: SimStep::new(9),
            }],
        }),
        hebbian: Some(HebbianEngineSnapshot {
            config: HebbianConfig {
                eta: 0.1,
                w_max_na: 2.0,
            },
            enabled: true,
            last_processed_step: Some(SimStep::new(9)),
        }),
        homeostasis: Some(HomeostasisEngineSnapshot {
            config: HomeostasisConfig::default(),
            population: vec![source, target],
            spike_counts: vec![
                HomeostasisSpikeCountSnapshot {
                    neuron_id: source,
                    spike_count: 0,
                },
                HomeostasisSpikeCountSnapshot {
                    neuron_id: target,
                    spike_count: 2,
                },
            ],
            processed_calls_in_window: 9,
            last_processed_step: Some(SimStep::new(9)),
        }),
        event_log: LearningEventLog::new(16).unwrap().snapshot(),
    };
    let mut coordinator = PlasticityCoordinator::restore(snapshot, &graph).unwrap();
    let report = coordinator
        .process_step(&mut graph, SimStep::new(10), &[source, target])
        .unwrap();

    let expected = [
        (1.0, 1.0367879441171441),
        (1.0367879441171441, 1.1331091497054298),
        (1.1331091497054298, 1.0764536922201582),
    ];
    assert_eq!(report.appended_events.len(), 3);
    assert_eq!(
        report
            .appended_events
            .iter()
            .map(|event| event.rule)
            .collect::<Vec<_>>(),
        vec![LearningRule::Stdp, LearningRule::Hebbian, LearningRule::Homeostasis]
    );
    for (event, (old, new)) in report.appended_events.iter().zip(expected) {
        assert!((event.old_weight_na - old).abs() <= 1.0e-12);
        assert!((event.new_weight_na - new).abs() <= 1.0e-12);
    }
    assert_eq!(graph.synapse(edge).unwrap().weight_na, expected[2].1);
}

#[test]
fn hc_014_orders_multiple_rule_events_by_synapse_id() {
    fn replay() -> Vec<LearningEvent> {
        let mut graph = SparseGraph::new();
        let source_a = graph.add_neuron().unwrap();
        let source_b = graph.add_neuron().unwrap();
        let target = graph.add_neuron().unwrap();
        let edge_a = graph
            .add_synapse(source_a, target, SynapsePolarity::Excitatory, 1.0, 1)
            .unwrap();
        let edge_b = graph
            .add_synapse(source_b, target, SynapsePolarity::Excitatory, 1.0, 1)
            .unwrap();
        let mut coordinator = PlasticityCoordinator::new(
            PlasticityMode::HebbianOnly,
            &graph,
            None,
            Some(HebbianEngine::new(HebbianConfig {
                eta: 0.1,
                w_max_na: 2.0,
            }).unwrap()),
            None,
            LearningEventLog::new(16).unwrap(),
        )
        .unwrap();
        let report = coordinator
            .process_step(&mut graph, SimStep::ZERO, &[target])
            .unwrap();
        assert_eq!(
            report.appended_events.iter().map(|event| event.synapse_id).collect::<Vec<_>>(),
            vec![edge_a, edge_b]
        );
        report.appended_events
    }

    assert_eq!(replay(), replay());
}

#[test]
fn hc_019_omits_zero_delta_and_clamp_noop_events() {
    let (mut zero_graph, source, target, _, _) = graph_with_edge(1.0);
    let mut zero_coordinator = PlasticityCoordinator::new(
        PlasticityMode::StdpOnly,
        &zero_graph,
        Some(stdp()),
        None,
        None,
        LearningEventLog::new(8).unwrap(),
    )
    .unwrap();
    let zero = zero_coordinator
        .process_step(&mut zero_graph, SimStep::ZERO, &[source, target])
        .unwrap();
    assert!(zero.appended_events.is_empty());
    assert!(zero_coordinator.event_log().events().next().is_none());

    let (mut clamp_graph, source, target, _, _) = graph_with_edge(2.0);
    let mut clamp_coordinator = PlasticityCoordinator::new(
        PlasticityMode::StdpOnly,
        &clamp_graph,
        Some(stdp()),
        None,
        None,
        LearningEventLog::new(8).unwrap(),
    )
    .unwrap();
    clamp_coordinator
        .process_step(&mut clamp_graph, SimStep::ZERO, &[source])
        .unwrap();
    clamp_graph.drain_due(SimStep::new(1)).unwrap();
    let clamped = clamp_coordinator
        .process_step(&mut clamp_graph, SimStep::new(1), &[target])
        .unwrap();
    assert!(clamped.appended_events.is_empty());
    assert!(clamp_coordinator.event_log().events().next().is_none());
}
