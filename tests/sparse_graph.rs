use neuralcore::{
    GraphError, LifNeuron, LifParameters, NeuronModel, SimStep, SparseGraph, SynapsePolarity,
};

fn graph() -> SparseGraph {
    SparseGraph::new()
}

fn add_edge(
    graph: &mut SparseGraph,
    source: neuralcore::NeuronId,
    target: neuralcore::NeuronId,
    polarity: SynapsePolarity,
    weight_na: f64,
    delay_steps: u32,
) -> neuralcore::SynapseId {
    graph
        .add_synapse(source, target, polarity, weight_na, delay_steps)
        .expect("valid synapse")
}

#[test]
fn neuron_and_synapse_ids_reuse_slots_with_new_generations() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("neuron A");
    let b = graph.add_neuron().expect("neuron B");
    assert_eq!((a.slot(), a.generation()), (0, 1));
    assert_eq!((b.slot(), b.generation()), (1, 1));

    graph.remove_neuron(a).expect("remove A");
    let c = graph.add_neuron().expect("neuron C");
    assert_eq!((c.slot(), c.generation()), (0, 2));
    assert_eq!(graph.query_neuron(a), Err(GraphError::StaleNeuronId(a)));
    assert!(graph.query_neuron(c).is_ok());

    let first = add_edge(&mut graph, c, b, SynapsePolarity::Excitatory, 0.5, 1);
    graph.remove_synapse(first).expect("remove first edge");
    let second = add_edge(&mut graph, b, c, SynapsePolarity::Inhibitory, 0.25, 2);
    assert_eq!((first.slot(), first.generation()), (0, 1));
    assert_eq!((second.slot(), second.generation()), (0, 2));
    assert_eq!(graph.synapse(first), Err(GraphError::StaleSynapseId(first)));
}

#[test]
fn directed_edges_are_unique_but_reverse_and_self_edges_are_allowed() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    let ab = add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 1);

    assert_eq!(
        graph.add_synapse(a, b, SynapsePolarity::Inhibitory, 0.2, 1),
        Err(GraphError::DuplicateSynapse {
            source: a,
            target: b
        })
    );
    let ba = add_edge(&mut graph, b, a, SynapsePolarity::Inhibitory, 0.2, 1);
    let aa = add_edge(&mut graph, a, a, SynapsePolarity::Excitatory, 0.1, 1);

    assert_ne!(ab, ba);
    assert_ne!(ab, aa);
    assert_eq!(graph.stats().neuron_count, 2);
    assert_eq!(graph.stats().synapse_count, 3);
    assert_eq!(graph.query_neuron(a).expect("A").out_degree, 2);
    assert_eq!(graph.query_neuron(a).expect("A").in_degree, 2);
}

#[test]
fn synapse_update_preserves_identity_and_changes_signed_current() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    let id = add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 2);

    let updated = graph
        .update_synapse(id, SynapsePolarity::Inhibitory, 0.75, 3)
        .expect("update edge");
    assert_eq!(updated.id, id);
    assert_eq!(updated.signed_current_na(), -0.75);
    assert_eq!(updated.delay_steps, 3);
}

#[test]
fn pending_event_keeps_synapse_values_from_scheduling_time() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    let edge = add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 2);

    graph.drain_due(SimStep::new(1)).expect("step 1");
    graph.schedule_spike(a, SimStep::new(1)).expect("A spike");
    graph
        .update_synapse(edge, SynapsePolarity::Inhibitory, 0.25, 1)
        .expect("update edge after scheduling");

    assert!(graph.drain_due(SimStep::new(2)).expect("step 2").is_empty());
    let delivered = graph.drain_due(SimStep::new(3)).expect("step 3");
    assert_eq!(delivered.len(), 1);
    assert_eq!(delivered[0].delivery_step, SimStep::new(3));
    assert_eq!(delivered[0].signed_current_na, 0.5);

    graph
        .schedule_spike(a, SimStep::new(3))
        .expect("A emits again");
    let updated_delivery = graph.drain_due(SimStep::new(4)).expect("step 4");
    assert_eq!(updated_delivery.len(), 1);
    assert_eq!(updated_delivery[0].delivery_step, SimStep::new(4));
    assert_eq!(updated_delivery[0].signed_current_na, -0.25);
}

#[test]
fn single_edge_is_delivered_only_at_its_due_step() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 2);

    assert!(graph.drain_due(SimStep::new(1)).expect("step 1").is_empty());
    let scheduled = graph
        .schedule_spike(a, SimStep::new(1))
        .expect("schedule A at step 1");
    assert_eq!(scheduled.len(), 1);
    assert_eq!(scheduled[0].event_id, 1);
    assert_eq!(scheduled[0].delivery_step, SimStep::new(3));

    assert!(graph.drain_due(SimStep::new(2)).expect("step 2").is_empty());
    let due = graph.drain_due(SimStep::new(3)).expect("step 3");
    assert_eq!(due.len(), 1);
    assert_eq!(due[0].source, a);
    assert_eq!(due[0].target, b);
    assert_eq!(due[0].signed_current_na, 0.5);
    assert_eq!(due[0].delivered_at_step, SimStep::new(3));
    assert!(graph.drain_due(SimStep::new(4)).expect("step 4").is_empty());
}

#[test]
fn branch_fan_in_is_delivered_in_stable_source_order() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    let c = graph.add_neuron().expect("C");
    let d = graph.add_neuron().expect("D");

    add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 2);
    add_edge(&mut graph, a, c, SynapsePolarity::Inhibitory, 0.25, 1);
    add_edge(&mut graph, b, d, SynapsePolarity::Excitatory, 0.75, 1);
    add_edge(&mut graph, c, d, SynapsePolarity::Inhibitory, 0.125, 2);

    assert!(graph.drain_due(SimStep::new(1)).expect("step 1").is_empty());
    graph.schedule_spike(a, SimStep::new(1)).expect("A spike");
    let at_two = graph.drain_due(SimStep::new(2)).expect("step 2");
    assert_eq!(at_two.len(), 1);
    assert_eq!(at_two[0].target, c);
    assert_eq!(at_two[0].signed_current_na, -0.25);
    graph.schedule_spike(c, SimStep::new(2)).expect("C spike");

    let at_three = graph.drain_due(SimStep::new(3)).expect("step 3");
    assert_eq!(at_three.len(), 1);
    assert_eq!(at_three[0].target, b);
    assert_eq!(at_three[0].signed_current_na, 0.5);
    graph.schedule_spike(b, SimStep::new(3)).expect("B spike");

    let at_four = graph.drain_due(SimStep::new(4)).expect("step 4");
    assert_eq!(at_four.len(), 2);
    assert_eq!((at_four[0].source, at_four[0].target), (b, d));
    assert_eq!(at_four[0].signed_current_na, 0.75);
    assert_eq!((at_four[1].source, at_four[1].target), (c, d));
    assert_eq!(at_four[1].signed_current_na, -0.125);
    assert!(graph.drain_due(SimStep::new(5)).expect("step 5").is_empty());
}

#[test]
fn scheduler_rejects_duplicate_emission_and_out_of_order_drain() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 1);

    assert!(matches!(
        graph.drain_due(SimStep::new(2)),
        Err(GraphError::OutOfOrderStep { .. })
    ));
    assert_eq!(graph.current_step(), SimStep::ZERO);
    graph.schedule_spike(a, SimStep::ZERO).expect("first spike");
    assert_eq!(
        graph.schedule_spike(a, SimStep::ZERO),
        Err(GraphError::DuplicateSpikeEmission {
            source: a,
            step: SimStep::ZERO
        })
    );
    assert_eq!(graph.stats().pending_event_count, 1);
}

#[test]
fn removing_synapse_cancels_its_pending_events() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    let edge = add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 5);
    graph.schedule_spike(a, SimStep::ZERO).expect("A spike");

    let report = graph.remove_synapse(edge).expect("remove edge");
    assert_eq!(report.removed_synapse, edge);
    assert_eq!(report.cancelled_events.len(), 1);
    assert_eq!(
        report.cancelled_events[0].reason,
        neuralcore::CancellationReason::SynapseRemoved
    );
    assert_eq!(graph.stats().pending_event_count, 0);
    for step in 1..=5 {
        assert!(
            graph
                .drain_due(SimStep::new(step))
                .expect("drain")
                .is_empty()
        );
    }
}

#[test]
fn removing_neuron_removes_incident_edges_and_cancels_queued_events() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    let c = graph.add_neuron().expect("C");
    add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.5, 3);
    add_edge(&mut graph, b, c, SynapsePolarity::Inhibitory, 0.25, 2);
    add_edge(&mut graph, a, c, SynapsePolarity::Excitatory, 0.1, 1);
    graph.schedule_spike(a, SimStep::ZERO).expect("A spike");
    graph.schedule_spike(b, SimStep::ZERO).expect("B spike");

    let report = graph.remove_neuron(b).expect("remove B");
    assert_eq!(report.removed_synapses.len(), 2);
    assert_eq!(report.cancelled_events.len(), 2);
    assert!(
        report
            .cancelled_events
            .iter()
            .all(|event| { event.reason == neuralcore::CancellationReason::NeuronRemoved })
    );
    assert_eq!(graph.query_neuron(b), Err(GraphError::StaleNeuronId(b)));
    assert_eq!(graph.stats().neuron_count, 2);
    assert_eq!(graph.stats().synapse_count, 1);
    assert_eq!(graph.stats().pending_event_count, 1);
    assert_eq!(graph.outgoing_synapses(a).expect("A edges").len(), 1);
}

#[test]
fn invalid_edges_do_not_mutate_graph() {
    let mut graph = graph();
    let a = graph.add_neuron().expect("A");
    let b = graph.add_neuron().expect("B");
    let before = graph.stats();

    for weight in [-0.1, f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(
            graph.add_synapse(a, b, SynapsePolarity::Excitatory, weight, 1),
            Err(GraphError::InvalidWeight)
        );
    }
    assert_eq!(
        graph.add_synapse(a, b, SynapsePolarity::Excitatory, 0.5, 0),
        Err(GraphError::InvalidDelay)
    );
    assert_eq!(graph.stats(), before);

    let stale = graph.remove_neuron(b).expect("remove B").removed_neuron;
    assert_eq!(
        graph.add_synapse(a, stale, SynapsePolarity::Excitatory, 0.5, 1),
        Err(GraphError::StaleNeuronId(stale))
    );
}

#[test]
fn repeated_runs_produce_identical_event_traces() {
    fn run_once() -> (
        Vec<neuralcore::DeliveredSynapticEvent>,
        neuralcore::GraphStats,
    ) {
        let mut graph = graph();
        let a = graph.add_neuron().expect("A");
        let b = graph.add_neuron().expect("B");
        let c = graph.add_neuron().expect("C");
        add_edge(&mut graph, a, b, SynapsePolarity::Excitatory, 0.2, 1);
        add_edge(&mut graph, a, c, SynapsePolarity::Inhibitory, 0.1, 2);
        let mut trace = Vec::new();

        for step in 1..=10 {
            let due = graph
                .drain_due(SimStep::new(step))
                .expect("sequential drain");
            trace.extend(due);
            if !step.is_multiple_of(2) {
                graph
                    .schedule_spike(a, SimStep::new(step))
                    .expect("A spike");
            }
        }
        (trace, graph.stats())
    }

    let expected = run_once();
    for _ in 0..100 {
        assert_eq!(run_once(), expected);
    }
}

#[test]
fn accepted_lif_spike_maps_to_integer_graph_step() {
    let parameters = LifParameters {
        dt_ms: 1.0,
        tau_m_ms: 10.0,
        resting_potential_mv: -65.0,
        reset_potential_mv: -65.0,
        threshold_potential_mv: -50.0,
        membrane_resistance_mohm: 100.0,
        refractory_period_ms: 2.0,
    };
    let mut lif = LifNeuron::new(parameters, -65.0, 0.0).expect("LIF model");
    let mut graph = graph();
    let source = graph.add_neuron().expect("source");
    let target = graph.add_neuron().expect("target");
    add_edge(
        &mut graph,
        source,
        target,
        SynapsePolarity::Excitatory,
        0.5,
        2,
    );

    let mut spike_step = None;
    for step in 1..=14 {
        assert!(
            graph
                .drain_due(SimStep::new(step))
                .expect("drain")
                .is_empty()
        );
        let report = lif.step(0.2).expect("LIF step");
        assert_eq!(report.time_ms, step as f64);
        if report.spike.is_some() {
            spike_step = Some(step);
            graph
                .schedule_spike(source, SimStep::new(step))
                .expect("schedule graph spike");
        }
    }
    assert_eq!(spike_step, Some(14));
    assert!(
        graph
            .drain_due(SimStep::new(15))
            .expect("step 15")
            .is_empty()
    );
    let delivered = graph.drain_due(SimStep::new(16)).expect("step 16");
    assert_eq!(delivered.len(), 1);
    assert_eq!(delivered[0].source, source);
    assert_eq!(delivered[0].target, target);
    assert_eq!(delivered[0].delivery_step, SimStep::new(16));
    assert_eq!(delivered[0].delivered_at_step, SimStep::new(16));
}
