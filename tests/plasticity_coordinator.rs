use neuralcore::{
    HebbianConfig, HebbianEngine, HomeostasisConfig, HomeostasisEngine, LearningEventLog,
    LearningEvent, LearningEventLogError, LearningEventLogSnapshot, LearningEventReason,
    LearningRule, PlasticityCoordinator, PlasticityCoordinatorError, PlasticityMode, SimStep,
    SparseGraph,
    StdpConfig, StdpEngine, SynapsePolarity,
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
fn coordinator_rejects_incompatible_combined_rule_intervals() {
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
}

#[test]
fn coordinator_rejects_preexisting_weight_outside_combined_interval() {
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
    let (mut graph_a, source_a, target_a, population_a, _) = graph_with_edge(1.0);
    let (mut graph_b, source_b, target_b, population_b, _) = graph_with_edge(1.0);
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
        graph_a
            .all_synapses()
            .iter()
            .map(|edge| edge.weight_na)
            .collect::<Vec<_>>(),
        graph_b
            .all_synapses()
            .iter()
            .map(|edge| edge.weight_na)
            .collect::<Vec<_>>()
    );
    assert_eq!(uninterrupted.snapshot(), resumed.snapshot());
}


#[test]
fn hc_020_event_log_sequence_overflow_rolls_back_graph_and_engine_state() {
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
