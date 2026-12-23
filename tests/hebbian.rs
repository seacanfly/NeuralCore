use neuralcore::{
    HebbianConfig, HebbianEngine, HebbianError, HebbianUpdateReason, SparseGraph, SynapsePolarity,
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
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 0.5);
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
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 0.5);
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

#[test]
fn hebbian_004_updates_only_existing_directed_edges_and_preserves_reciprocal_edges() {
    let mut graph = SparseGraph::new();
    let a = graph.add_neuron().unwrap();
    let b = graph.add_neuron().unwrap();
    let c = graph.add_neuron().unwrap();
    let d = graph.add_neuron().unwrap();
    let ab = graph
        .add_synapse(a, b, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    let ba = graph
        .add_synapse(b, a, SynapsePolarity::Excitatory, 0.25, 1)
        .unwrap();
    let cd = graph
        .add_synapse(c, d, SynapsePolarity::Excitatory, 0.75, 1)
        .unwrap();
    let mut engine = HebbianEngine::new(config()).unwrap();

    let report = tick(&mut engine, &mut graph, &[a, b]);

    close(graph.synapse(ab).unwrap().weight_na, 0.625);
    close(graph.synapse(ba).unwrap().weight_na, 0.4375);
    close(graph.synapse(cd).unwrap().weight_na, 0.75);
    assert_eq!(graph.stats().synapse_count, 3);
    assert_eq!(report.weight_updates.len(), 2);
    assert!(report.weight_updates[0].synapse_id < report.weight_updates[1].synapse_id);
}

#[test]
fn hebbian_005_repeated_coactivity_follows_soft_saturation_recurrence() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 0.5);
    let mut engine = HebbianEngine::new(config()).unwrap();
    let iterations = 100_u32;

    for _ in 0..iterations {
        tick(&mut engine, &mut graph, &[source, target]);
    }

    let expected = 1.0 - 0.5 * 0.75_f64.powi(iterations as i32);
    close(graph.synapse(edge).unwrap().weight_na, expected);
    assert!(graph.synapse(edge).unwrap().weight_na <= 1.0);
}

#[test]
fn hebbian_006_coactive_and_inactive_inputs_follow_binary_oja_update() {
    let mut graph = SparseGraph::new();
    let active_source = graph.add_neuron().unwrap();
    let inactive_source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let active_edge = graph
        .add_synapse(active_source, target, SynapsePolarity::Excitatory, 0.8, 1)
        .unwrap();
    let inactive_edge = graph
        .add_synapse(inactive_source, target, SynapsePolarity::Excitatory, 0.6, 1)
        .unwrap();
    let mut engine = HebbianEngine::new(config()).unwrap();

    let report = tick(&mut engine, &mut graph, &[active_source, target]);

    close(graph.synapse(active_edge).unwrap().weight_na, 0.85);
    close(graph.synapse(inactive_edge).unwrap().weight_na, 0.45);
    assert_eq!(report.potentiated_count, 1);
    assert_eq!(report.depressed_count, 1);
    assert_eq!(report.weight_updates.len(), 2);
    assert_eq!(
        report.weight_updates[0].reason,
        HebbianUpdateReason::CoActivityPotentiation
    );
    assert_eq!(
        report.weight_updates[1].reason,
        HebbianUpdateReason::PostOnlyDepression
    );
}

#[test]
fn hebbian_007_zero_and_maximum_weights_remain_within_configured_bounds() {
    let mut graph = SparseGraph::new();
    let source_zero = graph.add_neuron().unwrap();
    let source_max = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let zero_edge = graph
        .add_synapse(source_zero, target, SynapsePolarity::Excitatory, 0.0, 1)
        .unwrap();
    let max_edge = graph
        .add_synapse(source_max, target, SynapsePolarity::Excitatory, 1.0, 1)
        .unwrap();
    let mut engine = HebbianEngine::new(config()).unwrap();

    let report = tick(&mut engine, &mut graph, &[source_zero, source_max, target]);

    close(graph.synapse(zero_edge).unwrap().weight_na, 0.25);
    close(graph.synapse(max_edge).unwrap().weight_na, 1.0);
    assert_eq!(report.visited_incoming_excitatory_count, 2);
    assert_eq!(report.potentiated_count, 1);
    assert_eq!(report.depressed_count, 0);
    assert_eq!(
        report.weight_updates.len(),
        report.potentiated_count + report.depressed_count
    );
    assert!(
        !report
            .weight_updates
            .iter()
            .any(|update| update.synapse_id == max_edge)
    );
    assert!(graph.synapse(zero_edge).unwrap().weight_na >= 0.0);
    assert!(graph.synapse(max_edge).unwrap().weight_na <= 1.0);
}

#[test]
fn hebbian_008_out_of_range_existing_weight_fails_without_partial_graph_mutation() {
    let mut graph = SparseGraph::new();
    let active_source = graph.add_neuron().unwrap();
    let inactive_source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let first = graph
        .add_synapse(active_source, target, SynapsePolarity::Excitatory, 0.4, 1)
        .unwrap();
    let second = graph
        .add_synapse(inactive_source, target, SynapsePolarity::Excitatory, 0.9, 1)
        .unwrap();
    let mut engine = HebbianEngine::new(HebbianConfig {
        eta: 0.25,
        w_max_na: 0.8,
    })
    .unwrap();
    let step = graph.current_step();
    graph.schedule_spike(active_source, step).unwrap();
    graph.schedule_spike(target, step).unwrap();

    assert!(matches!(
        engine.process_step(&mut graph, step, &[active_source, target]),
        Err(HebbianError::WeightOutsideBounds(id)) if id == second
    ));
    close(graph.synapse(first).unwrap().weight_na, 0.4);
    close(graph.synapse(second).unwrap().weight_na, 0.9);

    // Failed processing must not bind the graph or consume the step guard.
    graph
        .update_synapse(second, SynapsePolarity::Excitatory, 0.7, 1)
        .unwrap();
    let recovered = engine
        .process_step(&mut graph, step, &[active_source, target])
        .unwrap();
    assert_eq!(recovered.weight_updates.len(), 2);
    close(graph.synapse(first).unwrap().weight_na, 0.5);
    close(graph.synapse(second).unwrap().weight_na, 0.525);
}

#[test]
fn hebbian_009_inhibitory_exclusion_self_loop_and_topology_are_preserved() {
    let mut graph = SparseGraph::new();
    let source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let inhibitory_source = graph.add_neuron().unwrap();
    let excitatory = graph
        .add_synapse(source, target, SynapsePolarity::Excitatory, 0.5, 2)
        .unwrap();
    let inhibitory = graph
        .add_synapse(
            inhibitory_source,
            target,
            SynapsePolarity::Inhibitory,
            0.5,
            3,
        )
        .unwrap();
    let self_loop = graph
        .add_synapse(target, target, SynapsePolarity::Excitatory, 0.4, 1)
        .unwrap();
    let before_excitatory = graph.synapse(excitatory).unwrap();
    let before_inhibitory = graph.synapse(inhibitory).unwrap();
    let before_self_loop = graph.synapse(self_loop).unwrap();
    let before_stats = graph.stats();
    let mut engine = HebbianEngine::new(config()).unwrap();

    let report = tick(&mut engine, &mut graph, &[source, target]);

    let after_excitatory = graph.synapse(excitatory).unwrap();
    let after_inhibitory = graph.synapse(inhibitory).unwrap();
    let after_self_loop = graph.synapse(self_loop).unwrap();
    close(after_excitatory.weight_na, 0.625);
    close(after_inhibitory.weight_na, 0.5);
    close(after_self_loop.weight_na, 0.55);
    assert_eq!(graph.stats().synapse_count, before_stats.synapse_count);
    assert_eq!(after_excitatory.source, before_excitatory.source);
    assert_eq!(after_excitatory.target, before_excitatory.target);
    assert_eq!(after_excitatory.polarity, before_excitatory.polarity);
    assert_eq!(after_excitatory.delay_steps, before_excitatory.delay_steps);
    assert_eq!(after_inhibitory.source, before_inhibitory.source);
    assert_eq!(after_inhibitory.target, before_inhibitory.target);
    assert_eq!(after_inhibitory.polarity, before_inhibitory.polarity);
    assert_eq!(after_inhibitory.delay_steps, before_inhibitory.delay_steps);
    assert_eq!(after_self_loop.source, before_self_loop.source);
    assert_eq!(after_self_loop.target, before_self_loop.target);
    assert_eq!(after_self_loop.polarity, before_self_loop.polarity);
    assert_eq!(after_self_loop.delay_steps, before_self_loop.delay_steps);
    assert_eq!(report.visited_incoming_excitatory_count, 2);
    assert_eq!(report.weight_updates.len(), 2);
}

#[test]
fn hebbian_010_rejects_duplicate_spikes_step_mismatch_and_repeated_steps() {
    let (mut graph, source, target, _) = one_edge(SynapsePolarity::Excitatory, 0.5);
    let mut engine = HebbianEngine::new(config()).unwrap();
    let step = graph.current_step();

    assert!(matches!(
        engine.process_step(&mut graph, step, &[source, source]),
        Err(HebbianError::DuplicateSpike(id)) if id == source
    ));
    assert!(matches!(
        engine.process_step(&mut graph, step.checked_add(1).unwrap(), &[]),
        Err(HebbianError::StepMismatch { .. })
    ));

    engine
        .process_step(&mut graph, step, &[source, target])
        .unwrap();
    assert!(matches!(
        engine.process_step(&mut graph, step, &[]),
        Err(HebbianError::StepNotIncreasing { .. })
    ));
}

#[test]
fn hebbian_011_disable_and_reenable_has_no_latent_activity() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 0.5);
    let mut engine = HebbianEngine::new(config()).unwrap();
    engine.set_enabled(false);

    let disabled = tick(&mut engine, &mut graph, &[source, target]);
    close(graph.synapse(edge).unwrap().weight_na, 0.5);
    assert!(!disabled.enabled);
    assert_eq!(disabled.visited_incoming_excitatory_count, 0);
    assert!(disabled.weight_updates.is_empty());

    engine.set_enabled(true);
    let enabled = tick(&mut engine, &mut graph, &[source, target]);
    close(graph.synapse(edge).unwrap().weight_na, 0.625);
    assert!(enabled.enabled);
    assert_eq!(enabled.potentiated_count, 1);
}

#[test]
fn hebbian_012_identical_input_replay_produces_identical_reports_and_weights() {
    fn replay() -> (Vec<neuralcore::HebbianStepReport>, f64) {
        let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 0.33);
        let mut engine = HebbianEngine::new(config()).unwrap();
        let mut reports = Vec::new();
        for spikes in [
            vec![source, target],
            vec![target],
            vec![source],
            vec![source, target],
            vec![],
        ] {
            reports.push(tick(&mut engine, &mut graph, &spikes));
        }
        (reports, graph.synapse(edge).unwrap().weight_na)
    }

    assert_eq!(replay(), replay());
}

#[test]
fn hebbian_015_ten_thousand_steps_remain_finite_and_bounded() {
    let (mut graph, source, target, edge) = one_edge(SynapsePolarity::Excitatory, 0.5);
    let mut engine = HebbianEngine::new(config()).unwrap();

    for index in 0..10_000 {
        if index % 2 == 0 {
            tick(&mut engine, &mut graph, &[source, target]);
        } else {
            tick(&mut engine, &mut graph, &[target]);
        }
        let weight = graph.synapse(edge).unwrap().weight_na;
        assert!(weight.is_finite());
        assert!((0.0..=1.0).contains(&weight));
    }
}

#[test]
fn hebbian_013_engine_is_bound_to_one_graph_and_has_no_trace_snapshot_api() {
    let (mut first_graph, source, target, _) = one_edge(SynapsePolarity::Excitatory, 0.5);
    let mut engine = HebbianEngine::new(config()).unwrap();
    let first_step = first_graph.current_step();
    engine
        .process_step(&mut first_graph, first_step, &[source, target])
        .unwrap();

    let (mut second_graph, second_source, second_target, _) =
        one_edge(SynapsePolarity::Excitatory, 0.5);
    let second_step = second_graph.current_step();
    assert!(matches!(
        engine.process_step(
            &mut second_graph,
            second_step,
            &[second_source, second_target]
        ),
        Err(HebbianError::GraphIdentityMismatch)
    ));
    assert!(
        std::mem::size_of::<HebbianEngine>() <= 64,
        "HebbianEngine must remain a fixed-size, memoryless controller"
    );
}

#[test]
fn hebbian_014_hebbian_only_stdp_only_and_no_learning_controls_are_isolated() {
    use neuralcore::{StdpConfig, StdpEngine};

    fn stdp_config() -> StdpConfig {
        StdpConfig {
            a_plus_na: 0.1,
            a_minus_na: 0.12,
            tau_pre_steps: 20.0,
            tau_post_steps: 25.0,
            w_min_na: 0.0,
            w_max_na: 2.0,
        }
    }

    fn dual_tick(
        graph: &mut SparseGraph,
        hebbian: &mut HebbianEngine,
        stdp: &mut StdpEngine,
        spikes: &[neuralcore::NeuronId],
    ) -> (neuralcore::HebbianStepReport, neuralcore::StdpStepReport) {
        let step = graph.current_step();
        for spike in spikes {
            graph.schedule_spike(*spike, step).unwrap();
        }
        let hebbian_report = hebbian.process_step(graph, step, spikes).unwrap();
        let stdp_report = stdp.process_step(graph, step, spikes).unwrap();
        graph.drain_due(step.checked_add(1).unwrap()).unwrap();
        (hebbian_report, stdp_report)
    }

    // Hebbian-only: same-step coactivity changes the weight while STDP is disabled.
    let (mut hebb_graph, hebb_source, hebb_target, hebb_edge) =
        one_edge(SynapsePolarity::Excitatory, 1.0);
    let mut hebbian = HebbianEngine::new(HebbianConfig {
        eta: 0.25,
        w_max_na: 2.0,
    })
    .unwrap();
    let mut stdp = StdpEngine::new(stdp_config()).unwrap();
    stdp.set_enabled(false);
    let (hebbian_report, stdp_report) = dual_tick(
        &mut hebb_graph,
        &mut hebbian,
        &mut stdp,
        &[hebb_source, hebb_target],
    );
    assert_eq!(hebbian_report.potentiated_count, 1);
    assert!(stdp_report.weight_updates.is_empty());
    close(hebb_graph.synapse(hebb_edge).unwrap().weight_na, 1.25);

    // STDP-only: causal timing changes the weight while Hebbian is disabled.
    let (mut stdp_graph, stdp_source, stdp_target, stdp_edge) =
        one_edge(SynapsePolarity::Excitatory, 1.0);
    let mut hebbian = HebbianEngine::new(HebbianConfig {
        eta: 0.25,
        w_max_na: 2.0,
    })
    .unwrap();
    hebbian.set_enabled(false);
    let mut stdp = StdpEngine::new(stdp_config()).unwrap();
    let (pre_report, _) = dual_tick(&mut stdp_graph, &mut hebbian, &mut stdp, &[stdp_source]);
    let (post_report, stdp_post_report) =
        dual_tick(&mut stdp_graph, &mut hebbian, &mut stdp, &[stdp_target]);
    assert!(pre_report.weight_updates.is_empty());
    assert!(post_report.weight_updates.is_empty());
    assert_eq!(stdp_post_report.weight_updates.len(), 1);
    assert!(stdp_graph.synapse(stdp_edge).unwrap().weight_na > 1.0);

    // No-learning: both rule engines are disabled, so same-step coactivity is inert.
    let (mut no_learning_graph, no_learning_source, no_learning_target, no_learning_edge) =
        one_edge(SynapsePolarity::Excitatory, 1.0);
    let mut hebbian = HebbianEngine::new(HebbianConfig {
        eta: 0.25,
        w_max_na: 2.0,
    })
    .unwrap();
    hebbian.set_enabled(false);
    let mut stdp = StdpEngine::new(stdp_config()).unwrap();
    stdp.set_enabled(false);
    let (no_learning_hebbian, no_learning_stdp) = dual_tick(
        &mut no_learning_graph,
        &mut hebbian,
        &mut stdp,
        &[no_learning_source, no_learning_target],
    );
    assert!(no_learning_hebbian.weight_updates.is_empty());
    assert!(no_learning_stdp.weight_updates.is_empty());
    close(
        no_learning_graph
            .synapse(no_learning_edge)
            .unwrap()
            .weight_na,
        1.0,
    );
}
