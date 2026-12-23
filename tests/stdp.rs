use neuralcore::{SimStep, SparseGraph, StdpConfig, StdpEngine, StdpError, SynapsePolarity};

fn config() -> StdpConfig {
    StdpConfig {
        a_plus_na: 0.1,
        a_minus_na: 0.12,
        tau_pre_steps: 20.0,
        tau_post_steps: 25.0,
        w_min_na: 0.0,
        w_max_na: 2.0,
    }
}

fn one_edge(
    polarity: SynapsePolarity,
    weight: f64,
    delay: u32,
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
        .add_synapse(source, target, polarity, weight, delay)
        .unwrap();
    (graph, source, target, edge)
}

fn tick(
    engine: &mut StdpEngine,
    graph: &mut SparseGraph,
    spikes: &[neuralcore::NeuronId],
) -> neuralcore::StdpStepReport {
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
fn stdp_001_validates_finite_config_and_parameter_boundaries() {
    assert!(StdpEngine::new(config()).is_ok());
    for invalid in [
        StdpConfig {
            a_plus_na: f64::NAN,
            ..config()
        },
        StdpConfig {
            a_minus_na: f64::INFINITY,
            ..config()
        },
        StdpConfig {
            a_plus_na: -0.1,
            ..config()
        },
        StdpConfig {
            tau_pre_steps: 0.0,
            ..config()
        },
        StdpConfig {
            tau_post_steps: -1.0,
            ..config()
        },
        StdpConfig {
            w_min_na: -0.1,
            ..config()
        },
        StdpConfig {
            w_min_na: 2.1,
            w_max_na: 2.0,
            ..config()
        },
        StdpConfig {
            w_max_na: f64::INFINITY,
            ..config()
        },
    ] {
        assert!(matches!(
            StdpEngine::new(invalid),
            Err(StdpError::InvalidConfig)
        ));
    }
}

#[test]
fn stdp_002_causal_pre_before_post_matches_analytic_reference() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 2);
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    for _ in 1..5 {
        tick(&mut engine, &mut graph, &[]);
    }
    let report = tick(&mut engine, &mut graph, &[target]);
    close(report.weight_updates[0].delta_na, 0.077_880_078_307_140_5);
    close(graph.synapse(edge).unwrap().weight_na, 1.0778800783071405);
}

#[test]
fn stdp_003_anti_causal_post_before_pre_matches_analytic_reference() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 2);
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[target]);
    for _ in 1..5 {
        tick(&mut engine, &mut graph, &[]);
    }
    let report = tick(&mut engine, &mut graph, &[source]);
    close(report.weight_updates[0].delta_na, -0.09824769036935782);
    close(graph.synapse(edge).unwrap().weight_na, 0.9017523096306421);
}

#[test]
fn stdp_004_same_step_zero_lag_pair_is_neutral() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    let report = tick(&mut engine, &mut graph, &[target, source]);
    assert_eq!(report.weight_updates.len(), 1);
    close(report.weight_updates[0].delta_na, 0.0);
    close(graph.synapse(edge).unwrap().weight_na, 1.0);
    let trace = &engine.snapshot().traces[0];
    close(trace.pre_trace, 1.0);
    close(trace.post_trace, 1.0);
}

#[test]
fn stdp_self_loop_same_step_spike_updates_both_traces_without_pair_delta() {
    let mut graph = SparseGraph::new();
    let neuron = graph.add_neuron().unwrap();
    let edge = graph
        .add_synapse(neuron, neuron, SynapsePolarity::Excitatory, 1.0, 1)
        .unwrap();
    let mut engine = StdpEngine::new(config()).unwrap();

    let report = tick(&mut engine, &mut graph, &[neuron]);
    close(report.weight_updates[0].delta_na, 0.0);
    close(graph.synapse(edge).unwrap().weight_na, 1.0);
    close(engine.snapshot().traces[0].pre_trace, 1.0);
    close(engine.snapshot().traces[0].post_trace, 1.0);
}

#[test]
fn stdp_005_pre_trace_decay_matches_all_frozen_time_deltas() {
    for delta in [1_u64, 2, 5, 10, 20] {
        let (mut graph, source, _, _) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
        let mut engine = StdpEngine::new(config()).unwrap();
        tick(&mut engine, &mut graph, &[source]);
        for _ in 0..delta {
            tick(&mut engine, &mut graph, &[]);
        }
        close(
            engine.snapshot().traces[0].pre_trace,
            (-(delta as f64) / 20.0).exp(),
        );
    }
}

#[test]
fn stdp_006_post_trace_decay_matches_all_frozen_time_deltas() {
    for delta in [1_u64, 2, 5, 10, 20] {
        let (mut graph, _, target, _) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
        let mut engine = StdpEngine::new(config()).unwrap();
        tick(&mut engine, &mut graph, &[target]);
        for _ in 0..delta {
            tick(&mut engine, &mut graph, &[]);
        }
        close(
            engine.snapshot().traces[0].post_trace,
            (-(delta as f64) / 25.0).exp(),
        );
    }
}

#[test]
fn stdp_007_all_same_step_contributions_use_prior_decayed_traces() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    tick(&mut engine, &mut graph, &[target]);
    let report = tick(&mut engine, &mut graph, &[source, target]);
    let expected = -0.12 * (-1.0_f64 / 25.0).exp() + 0.1 * (-2.0_f64 / 20.0).exp();
    close(report.weight_updates[0].delta_na, expected);
    assert_eq!(graph.synapse(edge).unwrap().id, edge);
}

#[test]
fn stdp_scheduler_keeps_already_queued_current_after_weight_update() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();

    let step_zero = graph.current_step();
    graph.schedule_spike(source, step_zero).unwrap();
    engine
        .process_step(&mut graph, step_zero, &[source])
        .unwrap();
    graph.drain_due(step_zero.checked_add(1).unwrap()).unwrap();

    let step_one = graph.current_step();
    graph.schedule_spike(source, step_one).unwrap();
    graph.schedule_spike(target, step_one).unwrap();
    let report = engine
        .process_step(&mut graph, step_one, &[source, target])
        .unwrap();
    assert!(report.weight_updates[0].new_weight_na > 1.0);
    let delivered = graph.drain_due(step_one.checked_add(1).unwrap()).unwrap();
    assert_eq!(delivered.len(), 1);
    close(delivered[0].signed_current_na, 1.0);
    assert!(graph.synapse(edge).unwrap().weight_na > 1.0);
}

#[test]
fn stdp_008_multiple_synapses_are_reported_in_stable_id_order() {
    let mut graph = SparseGraph::new();
    let a = graph.add_neuron().unwrap();
    let b = graph.add_neuron().unwrap();
    let c = graph.add_neuron().unwrap();
    let first = graph
        .add_synapse(a, b, SynapsePolarity::Excitatory, 1.0, 1)
        .unwrap();
    let second = graph
        .add_synapse(c, b, SynapsePolarity::Inhibitory, 1.0, 2)
        .unwrap();
    let mut engine = StdpEngine::new(config()).unwrap();
    let report = tick(&mut engine, &mut graph, &[c, a]);
    assert_eq!(
        report
            .weight_updates
            .iter()
            .map(|item| item.synapse_id)
            .collect::<Vec<_>>(),
        vec![first, second]
    );
}

#[test]
fn stdp_009_weights_clamp_at_both_configured_bounds() {
    let mut upper = config();
    upper.a_plus_na = 5.0;
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.9, 1);
    let mut engine = StdpEngine::new(upper).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    let report = tick(&mut engine, &mut graph, &[target]);
    close(report.weight_updates[0].new_weight_na, 2.0);
    close(graph.synapse(edge).unwrap().weight_na, 2.0);

    let mut lower = config();
    lower.a_minus_na = 5.0;
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Inhibitory, 0.1, 1);
    let mut engine = StdpEngine::new(lower).unwrap();
    tick(&mut engine, &mut graph, &[target]);
    let report = tick(&mut engine, &mut graph, &[source]);
    close(report.weight_updates[0].new_weight_na, 0.0);
    close(graph.synapse(edge).unwrap().weight_na, 0.0);
}

#[test]
fn stdp_010_invalid_numeric_state_fails_without_mutation() {
    let (mut graph, source, _, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    graph
        .update_synapse(edge, SynapsePolarity::Excitatory, 3.0, 1)
        .unwrap();
    let mut engine = StdpEngine::new(config()).unwrap();
    let before = engine.snapshot();
    let result = engine.process_step(&mut graph, SimStep::ZERO, &[source]);
    assert_eq!(result, Err(StdpError::WeightOutsideBounds(edge)));
    assert_eq!(engine.snapshot(), before);
    close(graph.synapse(edge).unwrap().weight_na, 3.0);
}

#[test]
fn stdp_011_polarity_and_delay_are_preserved_for_both_synapse_types() {
    let mut graph = SparseGraph::new();
    let a = graph.add_neuron().unwrap();
    let b = graph.add_neuron().unwrap();
    let c = graph.add_neuron().unwrap();
    let d = graph.add_neuron().unwrap();
    let exc = graph
        .add_synapse(a, b, SynapsePolarity::Excitatory, 1.0, 3)
        .unwrap();
    let inh = graph
        .add_synapse(c, d, SynapsePolarity::Inhibitory, 1.0, 5)
        .unwrap();
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[a, c]);
    tick(&mut engine, &mut graph, &[b, d]);
    assert_eq!(
        graph.synapse(exc).unwrap().polarity,
        SynapsePolarity::Excitatory
    );
    assert_eq!(graph.synapse(exc).unwrap().delay_steps, 3);
    assert_eq!(
        graph.synapse(inh).unwrap().polarity,
        SynapsePolarity::Inhibitory
    );
    assert_eq!(graph.synapse(inh).unwrap().delay_steps, 5);
}

#[test]
fn stdp_012_topology_and_generation_safe_synapse_ids_remain_unchanged() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 2);
    let before = graph.stats();
    let before_edge = graph.synapse(edge).unwrap();
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    tick(&mut engine, &mut graph, &[target]);
    let after = graph.synapse(edge).unwrap();
    assert_eq!(graph.stats().neuron_count, before.neuron_count);
    assert_eq!(graph.stats().synapse_count, before.synapse_count);
    assert_eq!(
        (after.id, after.source, after.target),
        (before_edge.id, before_edge.source, before_edge.target)
    );
}

#[test]
fn stdp_013_duplicate_neuron_spikes_are_rejected_before_mutation() {
    let (mut graph, source, _, _) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    let before = engine.snapshot();
    assert_eq!(
        engine.process_step(&mut graph, SimStep::ZERO, &[source, source]),
        Err(StdpError::DuplicateSpike(source))
    );
    assert_eq!(engine.snapshot(), before);
}

#[test]
fn stdp_014_step_mismatch_and_repeated_processing_are_rejected() {
    let (mut graph, source, _, _) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    let before = engine.snapshot();
    assert!(matches!(
        engine.process_step(&mut graph, SimStep::ZERO, &[]),
        Err(StdpError::StepMismatch { .. })
    ));
    assert_eq!(engine.snapshot(), before);

    let (mut repeated_graph, source, _, _) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut original = StdpEngine::new(config()).unwrap();
    original
        .process_step(&mut repeated_graph, SimStep::ZERO, &[source])
        .unwrap();
    let snapshot = original.snapshot();
    let mut restored = StdpEngine::restore(snapshot, &repeated_graph).unwrap();
    assert!(matches!(
        restored.process_step(&mut repeated_graph, SimStep::ZERO, &[]),
        Err(StdpError::StepNotIncreasing { .. })
    ));
}

#[test]
fn stdp_015_disable_clears_traces_and_prevents_latent_learning() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    engine.set_enabled(false);
    assert!(engine.snapshot().traces.is_empty());
    tick(&mut engine, &mut graph, &[target]);
    engine.set_enabled(true);
    let report = tick(&mut engine, &mut graph, &[target]);
    assert!(
        report
            .weight_updates
            .iter()
            .all(|update| update.delta_na == 0.0)
    );
    close(graph.synapse(edge).unwrap().weight_na, 1.0);
}

#[test]
fn stdp_016_failed_step_preserves_all_weights_and_engine_trace_state() {
    let mut graph = SparseGraph::new();
    let a = graph.add_neuron().unwrap();
    let b = graph.add_neuron().unwrap();
    let c = graph.add_neuron().unwrap();
    let first = graph
        .add_synapse(a, b, SynapsePolarity::Excitatory, 1.0, 1)
        .unwrap();
    let second = graph
        .add_synapse(c, b, SynapsePolarity::Excitatory, 3.0, 1)
        .unwrap();
    let mut engine = StdpEngine::new(config()).unwrap();
    let before = engine.snapshot();
    let result = engine.process_step(&mut graph, SimStep::ZERO, &[a, c]);
    assert_eq!(result, Err(StdpError::WeightOutsideBounds(second)));
    assert_eq!(engine.snapshot(), before);
    close(graph.synapse(first).unwrap().weight_na, 1.0);
    close(graph.synapse(second).unwrap().weight_na, 3.0);
}

#[test]
fn stdp_017_fixed_sequence_replay_is_bit_deterministic() {
    fn replay() -> (f64, Vec<neuralcore::StdpTraceSnapshot>) {
        let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Inhibitory, 1.0, 1);
        let mut engine = StdpEngine::new(config()).unwrap();
        for index in 0..100 {
            if index % 2 == 0 {
                tick(&mut engine, &mut graph, &[source]);
            } else {
                tick(&mut engine, &mut graph, &[target]);
            }
        }
        (
            graph.synapse(edge).unwrap().weight_na,
            engine.snapshot().traces,
        )
    }
    assert_eq!(replay(), replay());
}

#[test]
fn stdp_018_snapshot_restore_continuation_is_equivalent() {
    let (mut graph_a, source_a, target_a, edge_a) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine_a = StdpEngine::new(config()).unwrap();
    tick(&mut engine_a, &mut graph_a, &[source_a]);
    let snapshot = engine_a.snapshot();

    let (mut graph_b, source_b, target_b, edge_b) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    graph_b.schedule_spike(source_b, SimStep::ZERO).unwrap();
    graph_b.drain_due(SimStep::new(1)).unwrap();
    let mut engine_b = StdpEngine::restore(snapshot, &graph_b).unwrap();

    let report_a = tick(&mut engine_a, &mut graph_a, &[target_a]);
    let report_b = tick(&mut engine_b, &mut graph_b, &[target_b]);
    assert_eq!(report_a, report_b);
    assert_eq!(
        graph_a.synapse(edge_a).unwrap().weight_na.to_bits(),
        graph_b.synapse(edge_b).unwrap().weight_na.to_bits()
    );
    assert_eq!(engine_a.snapshot(), engine_b.snapshot());
}

#[test]
fn stdp_engine_rejects_a_different_graph_instance_with_matching_local_ids() {
    let (mut graph_a, source_a, _, _) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let (mut graph_b, source_b, _, edge_b) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    engine
        .process_step(&mut graph_a, SimStep::ZERO, &[source_a])
        .unwrap();
    let before = engine.snapshot();

    assert_eq!(
        engine.process_step(&mut graph_b, SimStep::ZERO, &[source_b]),
        Err(StdpError::GraphIdentityMismatch)
    );
    assert_eq!(engine.snapshot(), before);
    close(graph_b.synapse(edge_b).unwrap().weight_na, 1.0);
}

#[test]
fn stdp_019_restore_rejects_stale_deleted_synapse_trace_entries() {
    let (mut graph, source, _, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    let snapshot = engine.snapshot();
    graph.remove_synapse(edge).unwrap();
    assert!(matches!(
        StdpEngine::restore(snapshot, &graph),
        Err(StdpError::Graph(neuralcore::GraphError::StaleSynapseId(id))) if id == edge
    ));
}

#[test]
fn stdp_020_empty_spike_set_advances_trace_bookkeeping_without_weight_change() {
    let mut graph = SparseGraph::new();
    let source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let unrelated = graph.add_neuron().unwrap();
    let edge = graph
        .add_synapse(source, target, SynapsePolarity::Excitatory, 1.0, 1)
        .unwrap();
    let mut engine = StdpEngine::new(config()).unwrap();
    let empty_report = tick(&mut engine, &mut graph, &[]);
    assert!(empty_report.weight_updates.is_empty());
    let unrelated_report = tick(&mut engine, &mut graph, &[unrelated]);
    assert!(unrelated_report.weight_updates.is_empty());
    assert_eq!(unrelated_report.trace_count, 1);
    close(graph.synapse(edge).unwrap().weight_na, 1.0);
}

#[test]
fn stdp_021_tiny_tau_and_extreme_decay_remain_finite() {
    let mut cfg = config();
    cfg.tau_pre_steps = f64::MIN_POSITIVE;
    assert_eq!(SimStep::new(u64::MAX).checked_add(1), None);
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(cfg).unwrap();
    tick(&mut engine, &mut graph, &[source]);
    let report = tick(&mut engine, &mut graph, &[target]);
    close(report.weight_updates[0].delta_na, 0.0);
    assert!(
        engine
            .snapshot()
            .traces
            .iter()
            .all(|trace| trace.pre_trace.is_finite())
    );
    assert!(graph.synapse(edge).unwrap().weight_na.is_finite());
}

#[test]
fn stdp_snapshot_rejects_invalid_version_duplicate_and_nonfinite_trace() {
    let (mut graph, source, _, _) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    engine
        .process_step(&mut graph, SimStep::ZERO, &[source])
        .unwrap();
    let snapshot = engine.snapshot();

    let mut invalid_version = snapshot.clone();
    invalid_version.schema_version += 1;
    assert!(matches!(
        StdpEngine::restore(invalid_version, &graph),
        Err(StdpError::InvalidSnapshotVersion(_))
    ));

    let mut duplicate = snapshot.clone();
    let first_trace = duplicate.traces[0];
    duplicate.traces.push(first_trace);
    assert!(matches!(
        StdpEngine::restore(duplicate, &graph),
        Err(StdpError::InvalidTrace)
    ));

    let mut missing_trace = snapshot.clone();
    missing_trace.traces.clear();
    assert!(matches!(
        StdpEngine::restore(missing_trace, &graph),
        Err(StdpError::InvalidTrace)
    ));

    let mut nonfinite = snapshot;
    nonfinite.traces[0].pre_trace = f64::NAN;
    assert!(matches!(
        StdpEngine::restore(nonfinite, &graph),
        Err(StdpError::InvalidTrace)
    ));
}

#[test]
fn stdp_snapshot_after_reenable_before_next_enabled_step_restores_empty_trace_state() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    engine
        .process_step(&mut graph, SimStep::ZERO, &[source])
        .unwrap();

    engine.set_enabled(false);
    graph.drain_due(SimStep::new(1)).unwrap();
    engine
        .process_step(&mut graph, SimStep::new(1), &[])
        .unwrap();
    engine.set_enabled(true);

    let snapshot = engine.snapshot();
    assert!(!snapshot.traces_initialized);
    assert!(snapshot.traces.is_empty());

    let mut restored = StdpEngine::restore(snapshot, &graph).unwrap();
    graph.drain_due(SimStep::new(2)).unwrap();
    let report = restored
        .process_step(&mut graph, SimStep::new(2), &[target])
        .unwrap();

    assert!(restored.snapshot().traces_initialized);
    assert_eq!(report.trace_count, 1);
    assert_eq!(report.weight_updates.len(), 1);
    assert_eq!(report.weight_updates[0].synapse_id, edge);
    assert_eq!(report.weight_updates[0].delta_na, 0.0);
    assert_eq!(report.weight_updates[0].new_weight_na, 1.0);
}

#[test]
fn stdp_010_computed_overflow_is_rejected_before_graph_or_trace_commit() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 1.0, 1);
    let mut engine = StdpEngine::new(config()).unwrap();
    engine
        .process_step(&mut graph, SimStep::ZERO, &[source])
        .unwrap();
    graph.drain_due(SimStep::new(1)).unwrap();

    let mut snapshot = engine.snapshot();
    snapshot.config.a_plus_na = f64::MAX;
    snapshot.traces[0].pre_trace = f64::MAX;
    let mut restored = StdpEngine::restore(snapshot, &graph).unwrap();
    let before = restored.snapshot();
    graph.schedule_spike(target, SimStep::new(1)).unwrap();
    assert_eq!(
        restored.process_step(&mut graph, SimStep::new(1), &[target]),
        Err(StdpError::NumericalOverflow)
    );
    assert_eq!(restored.snapshot(), before);
    assert_eq!(graph.synapse(edge).unwrap().weight_na, 1.0);
}

#[test]
fn stdp_022_long_run_keeps_weights_and_traces_bounded_and_topology_fixed() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Inhibitory, 1.0, 4);
    let mut engine = StdpEngine::new(config()).unwrap();
    let before = graph.synapse(edge).unwrap();
    for index in 0..1_000 {
        if index % 2 == 0 {
            tick(&mut engine, &mut graph, &[source]);
        } else {
            tick(&mut engine, &mut graph, &[target]);
        }
        let synapse = graph.synapse(edge).unwrap();
        assert!((0.0..=2.0).contains(&synapse.weight_na));
        assert!(synapse.weight_na.is_finite());
        assert_eq!(synapse.polarity, before.polarity);
        assert_eq!(synapse.delay_steps, before.delay_steps);
    }
    assert_eq!(graph.stats().synapse_count, 1);
    assert!(engine.snapshot().traces.iter().all(|trace| {
        trace.pre_trace.is_finite()
            && trace.post_trace.is_finite()
            && trace.pre_trace >= 0.0
            && trace.post_trace >= 0.0
    }));
}
