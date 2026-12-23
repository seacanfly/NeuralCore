use std::collections::BTreeMap;

use neuralcore::{
    CoreConfig, HebbianConfig, HebbianEngine, HebbianEngineSnapshot, HomeostasisConfig, HomeostasisEngine,
    HomeostasisEngineSnapshot, HomeostasisSpikeCountSnapshot, LearningEvent, LearningEventLog,
    LearningEventLogError, LearningEventLogSnapshot, LearningEventReason, LearningRule,
    PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION, PlasticityCoordinator,
    PlasticityCoordinatorError, PlasticityCoordinatorSnapshot, PlasticityMode,
    STDP_SNAPSHOT_SCHEMA_VERSION, SimStep, SnapshotCodec, SparseGraph, StdpConfig, StdpEngine, StdpEngineSnapshot,
    StdpTraceSnapshot, SynapsePolarity,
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
        a_plus_na: 0.1,
        a_minus_na: 0.12,
        tau_pre_steps: 20.0,
        tau_post_steps: 25.0,
        w_min_na: 0.1,
        w_max_na: 2.0,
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

    for _ in 0..4 {
        tick(&mut uninterrupted, &mut graph_a, &[]).unwrap();
    }
    for next_step in 1..=4 {
        graph_b
            .drain_due(neuralcore::SimStep::new(next_step))
            .unwrap();
    }
    let snapshot = uninterrupted.snapshot();
    let mut resumed = PlasticityCoordinator::restore(snapshot, &graph_b).unwrap();

    for offset in 0..6 {
        let spikes_a = if offset % 2 == 0 {
            vec![source_a]
        } else {
            vec![target_a]
        };
        let spikes_b = if offset % 2 == 0 {
            vec![source_b]
        } else {
            vec![target_b]
        };
        let uninterrupted_report = tick(&mut uninterrupted, &mut graph_a, &spikes_a).unwrap();
        let resumed_report = tick(&mut resumed, &mut graph_b, &spikes_b).unwrap();
        assert_eq!(
            uninterrupted_report.appended_events,
            resumed_report.appended_events
        );
        assert_eq!(
            uninterrupted.event_log().snapshot(),
            resumed.event_log().snapshot()
        );
    }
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
        vec![
            LearningRule::Stdp,
            LearningRule::Hebbian,
            LearningRule::Homeostasis
        ]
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
            Some(
                HebbianEngine::new(HebbianConfig {
                    eta: 0.1,
                    w_max_na: 2.0,
                })
                .unwrap(),
            ),
            None,
            LearningEventLog::new(16).unwrap(),
        )
        .unwrap();
        let report = coordinator
            .process_step(&mut graph, SimStep::ZERO, &[target])
            .unwrap();
        assert_eq!(
            report
                .appended_events
                .iter()
                .map(|event| event.synapse_id)
                .collect::<Vec<_>>(),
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

#[test]
fn hc_023_rejects_invalid_plasticity_snapshot_before_exposing_coordinator() {
    let (graph, source, _target, population_member, edge) = graph_with_edge(0.75);
    let coordinator = combined(&graph, population_member, 2.0);
    let mut snapshot = coordinator.snapshot();
    let homeostasis = snapshot.homeostasis.as_mut().unwrap();
    homeostasis.population = vec![source, source];
    let before_weight = graph.synapse(edge).unwrap().weight_na;

    assert!(PlasticityCoordinator::restore(snapshot, &graph).is_err());
    assert_eq!(graph.synapse(edge).unwrap().weight_na, before_weight);
}

#[test]
fn hc_024_enforces_each_ablation_mode_without_inactive_rule_mutation() {
    let (mut stdp_graph, source, target, _population, _) = graph_with_edge(1.0);
    let mut stdp_only = PlasticityCoordinator::new(
        PlasticityMode::StdpOnly,
        &stdp_graph,
        Some(stdp()),
        None,
        None,
        LearningEventLog::new(16).unwrap(),
    )
    .unwrap();
    let stdp_report = stdp_only
        .process_step(&mut stdp_graph, SimStep::ZERO, &[source, target])
        .unwrap();
    assert!(stdp_report.stdp.is_some());
    assert!(stdp_report.hebbian.is_none());
    assert!(stdp_report.homeostasis.is_none());
    assert!(
        stdp_report
            .appended_events
            .iter()
            .all(|event| event.rule == LearningRule::Stdp)
    );

    let (mut hebbian_graph, source, target, _, _) = graph_with_edge(1.0);
    let mut hebbian_only = PlasticityCoordinator::new(
        PlasticityMode::HebbianOnly,
        &hebbian_graph,
        None,
        Some(hebbian(2.0)),
        None,
        LearningEventLog::new(16).unwrap(),
    )
    .unwrap();
    let hebbian_report = hebbian_only
        .process_step(&mut hebbian_graph, SimStep::ZERO, &[source, target])
        .unwrap();
    assert!(hebbian_report.stdp.is_none());
    assert!(hebbian_report.hebbian.is_some());
    assert!(hebbian_report.homeostasis.is_none());
    assert!(
        hebbian_report
            .appended_events
            .iter()
            .all(|event| event.rule == LearningRule::Hebbian)
    );

    let (mut homeostasis_graph, _, target, population, _) = graph_with_edge(1.0);
    let mut homeostasis_only = PlasticityCoordinator::new(
        PlasticityMode::HomeostasisOnly,
        &homeostasis_graph,
        None,
        None,
        Some(
            HomeostasisEngine::new(
                HomeostasisConfig::default(),
                vec![target, population],
                &homeostasis_graph,
            )
            .unwrap(),
        ),
        LearningEventLog::new(16).unwrap(),
    )
    .unwrap();
    let mut last_homeostasis_report = None;
    for _ in 0..10 {
        last_homeostasis_report =
            Some(tick(&mut homeostasis_only, &mut homeostasis_graph, &[target]).unwrap());
    }
    let homeostasis_report = last_homeostasis_report.unwrap();
    assert!(homeostasis_report.stdp.is_none());
    assert!(homeostasis_report.hebbian.is_none());
    assert!(homeostasis_report.homeostasis.unwrap().window_completed);
    assert!(
        homeostasis_report
            .appended_events
            .iter()
            .all(|event| event.rule == LearningRule::Homeostasis)
    );

    let (mut combined_graph, source, target, population, _) = graph_with_edge(1.0);
    let mut combined = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &combined_graph,
        Some(stdp()),
        Some(hebbian(2.0)),
        Some(
            HomeostasisEngine::new(
                HomeostasisConfig::default(),
                vec![target, population],
                &combined_graph,
            )
            .unwrap(),
        ),
        LearningEventLog::new(16).unwrap(),
    )
    .unwrap();
    let combined_report = combined
        .process_step(&mut combined_graph, SimStep::ZERO, &[source, target])
        .unwrap();
    assert!(combined_report.stdp.is_some());
    assert!(combined_report.hebbian.is_some());
    assert!(combined_report.homeostasis.is_some());
}

#[test]
fn hc_025_keeps_weights_finite_bounded_over_ten_thousand_steps() {
    let (mut graph, source, target, population, edge) = graph_with_edge(1.0);
    let mut coordinator = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &graph,
        Some(stdp()),
        Some(hebbian(2.0)),
        Some(
            HomeostasisEngine::new(
                HomeostasisConfig::default(),
                vec![target, population],
                &graph,
            )
            .unwrap(),
        ),
        LearningEventLog::new(64).unwrap(),
    )
    .unwrap();

    for step in 0..10_000 {
        let spikes = if step % 2 == 0 {
            vec![source]
        } else {
            vec![target]
        };
        tick(&mut coordinator, &mut graph, &spikes).unwrap();
        let weight = graph.synapse(edge).unwrap().weight_na;
        assert!(weight.is_finite());
        assert!((0.0..=2.0).contains(&weight));
    }
    let log = coordinator.event_log().snapshot();
    assert!(log.events.len() <= 64);
    assert_eq!(
        log.dropped_count,
        log.next_sequence - 1 - log.events.len() as u64
    );
    assert!(
        coordinator
            .snapshot()
            .homeostasis
            .unwrap()
            .processed_calls_in_window
            < 10
    );
}

#[test]
fn hc_026_replays_identical_fixture_to_identical_digests() {
    fn replay() -> (f64, neuralcore::PlasticityCoordinatorSnapshot) {
        let (mut graph, source, target, population, edge) = graph_with_edge(1.0);
        let mut coordinator = PlasticityCoordinator::new(
            PlasticityMode::Combined,
            &graph,
            Some(stdp()),
            Some(hebbian(2.0)),
            Some(
                HomeostasisEngine::new(
                    HomeostasisConfig::default(),
                    vec![target, population],
                    &graph,
                )
                .unwrap(),
            ),
            LearningEventLog::new(32).unwrap(),
        )
        .unwrap();
        for step in 0..10 {
            let spikes = match step % 3 {
                0 => vec![source],
                1 => vec![target],
                _ => Vec::new(),
            };
            tick(&mut coordinator, &mut graph, &spikes).unwrap();
        }
        (
            graph.synapse(edge).unwrap().weight_na,
            coordinator.snapshot(),
        )
    }

    let expected = replay();
    for _ in 0..100 {
        assert_eq!(replay(), expected);
    }
}

#[test]
fn hc_027_restores_after_window_boundary_without_duplicate_update() {
    let (mut graph_a, _, target_a, population_a, edge_a) = graph_with_edge(1.0);
    let mut uninterrupted = PlasticityCoordinator::new(
        PlasticityMode::HomeostasisOnly,
        &graph_a,
        None,
        None,
        Some(
            HomeostasisEngine::new(
                HomeostasisConfig::default(),
                vec![target_a, population_a],
                &graph_a,
            )
            .unwrap(),
        ),
        LearningEventLog::new(32).unwrap(),
    )
    .unwrap();
    for step in 0..10 {
        let spikes = if [1, 2, 4].contains(&step) {
            vec![target_a]
        } else {
            Vec::new()
        };
        tick(&mut uninterrupted, &mut graph_a, &spikes).unwrap();
    }
    let config = CoreConfig::new("hc-027-window-boundary-restore").unwrap();
    let bytes = SnapshotCodec::encode_current_with_plasticity(
        &config,
        &graph_a,
        &BTreeMap::new(),
        1,
        Some(&uninterrupted),
    )
    .unwrap();
    let mut restored = SnapshotCodec::decode(&bytes).unwrap();
    let mut resumed = restored.plasticity.take().unwrap();
    let mut graph_b = restored.graph;
    let target_b = target_a;
    let edge_b = edge_a;

    for step in 10..20 {
        let spikes = if step % 2 == 0 {
            vec![target_a]
        } else {
            Vec::new()
        };
        tick(&mut uninterrupted, &mut graph_a, &spikes).unwrap();
        let spikes_b = if step % 2 == 0 {
            vec![target_b]
        } else {
            Vec::new()
        };
        tick(&mut resumed, &mut graph_b, &spikes_b).unwrap();
    }
    assert_eq!(
        graph_a.synapse(edge_a).unwrap().weight_na,
        graph_b.synapse(edge_b).unwrap().weight_na
    );
    assert_eq!(uninterrupted.snapshot(), resumed.snapshot());
}

#[test]
fn hc_028_counts_population_without_incoming_excitatory_edges() {
    let mut graph = SparseGraph::new();
    let neuron = graph.add_neuron().unwrap();
    let mut coordinator = PlasticityCoordinator::new(
        PlasticityMode::HomeostasisOnly,
        &graph,
        None,
        None,
        Some(HomeostasisEngine::new(HomeostasisConfig::default(), vec![neuron], &graph).unwrap()),
        LearningEventLog::new(8).unwrap(),
    )
    .unwrap();
    let mut last = None;
    for _ in 0..10 {
        last = Some(tick(&mut coordinator, &mut graph, &[neuron]).unwrap());
    }
    let report = last.unwrap();
    assert!(report.homeostasis.unwrap().window_completed);
    assert!(report.appended_events.is_empty());
    assert_eq!(graph.stats().synapse_count, 0);
    assert!(coordinator.event_log().events().next().is_none());
}

#[test]
fn hc_030_rejects_nonconsecutive_steps_without_mutation() {
    let (mut graph, source, target, population, edge) = graph_with_edge(1.0);
    let mut coordinator = combined(&graph, population, 2.0);
    coordinator
        .process_step(&mut graph, SimStep::ZERO, &[source])
        .unwrap();
    graph.drain_due(SimStep::new(1)).unwrap();
    let before = coordinator.snapshot();
    let weight = graph.synapse(edge).unwrap().weight_na;
    assert!(
        coordinator
            .process_step(&mut graph, SimStep::new(2), &[target])
            .is_err()
    );
    assert_eq!(coordinator.snapshot(), before);
    assert_eq!(graph.synapse(edge).unwrap().weight_na, weight);
}

#[test]
fn hc_031_rejects_population_id_reused_with_new_generation() {
    let mut graph = SparseGraph::new();
    let old_population_id = graph.add_neuron().unwrap();
    let mut engine = HomeostasisEngine::new(
        HomeostasisConfig::default(),
        vec![old_population_id],
        &graph,
    )
    .unwrap();
    graph.remove_neuron(old_population_id).unwrap();
    let replacement = graph.add_neuron().unwrap();
    assert_eq!(replacement.slot(), old_population_id.slot());
    assert_ne!(replacement.generation(), old_population_id.generation());
    let before = engine.snapshot();

    assert!(engine.process_step(&mut graph, SimStep::ZERO, &[]).is_err());
    assert_eq!(engine.snapshot(), before);
}

#[test]
fn hc_032_documents_zero_weight_edge_cannot_be_revived_by_scaling() {
    let (mut graph, _, target, _, edge) = graph_with_edge(0.0);
    let mut engine =
        HomeostasisEngine::new(HomeostasisConfig::default(), vec![target], &graph).unwrap();
    let mut final_report = None;
    for step in 0..10 {
        final_report = Some(
            engine
                .process_step(&mut graph, SimStep::new(step), &[])
                .unwrap(),
        );
        graph.drain_due(SimStep::new(step + 1)).unwrap();
    }
    let report = final_report.unwrap();
    assert!(report.window_completed);
    assert!(report.weight_updates.is_empty());
    assert_eq!(graph.synapse(edge).unwrap().weight_na, 0.0);
}

#[test]
fn hc_033_rejects_factor_bounds_that_exclude_neutral_factor_one() {
    let mut graph = SparseGraph::new();
    let neuron = graph.add_neuron().unwrap();
    for config in [
        HomeostasisConfig {
            factor_min: 1.1,
            factor_max: 1.5,
            ..HomeostasisConfig::default()
        },
        HomeostasisConfig {
            factor_min: 0.5,
            factor_max: 0.9,
            ..HomeostasisConfig::default()
        },
    ] {
        assert!(HomeostasisEngine::new(config, vec![neuron], &graph).is_err());
    }
}

#[test]
fn hc_034_starts_windows_from_first_successful_call_not_step_modulo() {
    let (mut graph, _, target, _, edge) = graph_with_edge(1.0);
    for next_step in 1..=7 {
        graph.drain_due(SimStep::new(next_step)).unwrap();
    }
    let mut engine =
        HomeostasisEngine::new(HomeostasisConfig::default(), vec![target], &graph).unwrap();
    for offset in 0..10 {
        let step = SimStep::new(7 + offset);
        let report = engine.process_step(&mut graph, step, &[]).unwrap();
        assert_eq!(report.window_completed, offset == 9);
        graph.drain_due(SimStep::new(8 + offset)).unwrap();
    }
    assert!((graph.synapse(edge).unwrap().weight_na - 1.1).abs() <= 1.0e-12);
}

#[test]
fn hc_038_omits_zero_delta_stdp_candidate_from_event_audit() {
    let (mut graph, source, target, population, _) = graph_with_edge(1.0);
    let mut coordinator = combined(&graph, population, 2.0);
    let report = coordinator
        .process_step(&mut graph, SimStep::ZERO, &[source, target])
        .unwrap();
    assert!(
        report
            .stdp
            .as_ref()
            .unwrap()
            .weight_updates
            .iter()
            .any(|update| { update.old_weight_na == update.new_weight_na })
    );
    assert_eq!(
        report
            .appended_events
            .iter()
            .map(|event| event.rule)
            .collect::<Vec<_>>(),
        vec![LearningRule::Hebbian]
    );
}
