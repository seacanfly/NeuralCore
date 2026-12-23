use std::collections::BTreeMap;
use std::sync::Arc;

use neuralcore::activation::ActivationErrorKind;
use neuralcore::{
    ActivationBudget, ActivationEngine, ActivationOutcome, AllowAllGate, CoreConfig,
    GraphSnapshotError, LifNeuron, LifParameters, NeuronId, NeuronModel, RegionAssignments,
    SimStep, SnapshotCodec, SnapshotError, SparseGraph, SynapsePolarity, TopKPerRegionPolicy,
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

fn graph_fixture() -> (SparseGraph, [NeuronId; 3]) {
    let mut graph = SparseGraph::new();
    let first = graph.add_neuron().unwrap();
    let second = graph.add_neuron().unwrap();
    let third = graph.add_neuron().unwrap();
    graph
        .add_synapse(first, second, SynapsePolarity::Excitatory, 0.75, 2)
        .unwrap();
    graph
        .add_synapse(second, third, SynapsePolarity::Inhibitory, 0.25, 3)
        .unwrap();
    graph
        .add_synapse(third, first, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    graph.schedule_spike(first, SimStep::ZERO).unwrap();
    graph.schedule_spike(second, SimStep::ZERO).unwrap();
    graph.drain_due(SimStep::new(1)).unwrap();
    (graph, [first, second, third])
}

fn lif_models(ids: [NeuronId; 3]) -> BTreeMap<NeuronId, LifNeuron> {
    let mut first = LifNeuron::new(parameters(), -65.0, 0.0).unwrap();
    first.step(0.2).unwrap();
    let mut second = LifNeuron::new(parameters(), -65.0, 0.0).unwrap();
    second.step(2.0).unwrap();
    let mut third = LifNeuron::new(parameters(), -65.0, 0.0).unwrap();
    third.step(0.0).unwrap();
    BTreeMap::from([(ids[0], first), (ids[1], second), (ids[2], third)])
}

#[test]
fn snapshot_round_trip_preserves_graph_allocators_events_and_lif_state() {
    let config = CoreConfig::new("m05-roundtrip").unwrap();
    let (mut graph, ids) = graph_fixture();
    let mut models = lif_models(ids);

    let encoded = SnapshotCodec::encode(&config, &graph, &models, 42).unwrap();
    let mut restored = SnapshotCodec::decode(&encoded).unwrap();

    assert_eq!(restored.generation, 42);
    assert_eq!(restored.config, config);
    assert_eq!(restored.graph.current_step(), graph.current_step());
    assert_eq!(restored.graph.stats(), graph.stats());
    assert_eq!(restored.graph.stats().pending_event_count, 2);

    for id in ids {
        assert_eq!(
            restored.graph.query_neuron(id).unwrap(),
            graph.query_neuron(id).unwrap()
        );
        assert_eq!(
            restored.graph.outgoing_synapses(id).unwrap(),
            graph.outgoing_synapses(id).unwrap()
        );
        assert_eq!(
            restored.lif_neurons.get(&id).unwrap().parameters(),
            models.get(&id).unwrap().parameters()
        );
        assert_eq!(
            restored.lif_neurons.get(&id).unwrap().state(),
            models.get(&id).unwrap().state()
        );
    }

    for step in [2, 3] {
        let expected = graph.drain_due(SimStep::new(step)).unwrap();
        let actual = restored.graph.drain_due(SimStep::new(step)).unwrap();
        assert_eq!(actual, expected);
        for event in &expected {
            models
                .get_mut(&event.target)
                .unwrap()
                .step(event.signed_current_na)
                .unwrap();
        }
        for event in &actual {
            restored
                .lif_neurons
                .get_mut(&event.target)
                .unwrap()
                .step(event.signed_current_na)
                .unwrap();
        }
    }
    for id in ids {
        assert_eq!(
            restored.lif_neurons.get(&id).unwrap().state(),
            models.get(&id).unwrap().state()
        );
    }
    let expected_next = graph.schedule_spike(ids[2], graph.current_step()).unwrap();
    let actual_next = restored
        .graph
        .schedule_spike(ids[2], restored.graph.current_step())
        .unwrap();
    assert_eq!(actual_next, expected_next);
    assert_eq!(actual_next[0].event_id, 3);
}

#[test]
fn snapshot_preserves_pending_event_values_after_synapse_update() {
    let config = CoreConfig::new("pending-event-after-synapse-update").unwrap();
    let mut graph = SparseGraph::new();
    let source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    let synapse = graph
        .add_synapse(source, target, SynapsePolarity::Excitatory, 0.5, 2)
        .unwrap();

    let scheduled = graph.schedule_spike(source, SimStep::ZERO).unwrap();
    assert_eq!(scheduled.len(), 1);
    assert_eq!(scheduled[0].delivery_step, SimStep::new(2));
    assert_eq!(scheduled[0].signed_current_na, 0.5);

    // The pending event keeps the old current and due step even though the
    // live synapse changes its polarity, weight and delay.
    graph
        .update_synapse(synapse, SynapsePolarity::Inhibitory, 0.25, 1)
        .unwrap();

    let encoded = SnapshotCodec::encode(&config, &graph, &BTreeMap::new(), 7).unwrap();
    let mut restored = SnapshotCodec::decode(&encoded).unwrap();
    assert_eq!(
        restored.graph.synapse(synapse).unwrap().signed_current_na(),
        -0.25
    );

    for step in [1, 2] {
        let expected = graph.drain_due(SimStep::new(step)).unwrap();
        let actual = restored.graph.drain_due(SimStep::new(step)).unwrap();
        assert_eq!(actual, expected);
    }
}

#[test]
fn snapshot_encode_enforces_allocator_slot_limits_before_capture() {
    let config = CoreConfig::new("allocator-slot-preflight-limits").unwrap();

    let mut neuron_graph = SparseGraph::new();
    let first = neuron_graph.add_neuron().unwrap();
    let second = neuron_graph.add_neuron().unwrap();
    neuron_graph.remove_neuron(first).unwrap();
    neuron_graph.remove_neuron(second).unwrap();
    assert_eq!(neuron_graph.stats().neuron_count, 0);
    let neuron_limits = neuralcore::SnapshotLimits {
        max_neurons: 1,
        ..neuralcore::SnapshotLimits::default()
    };
    assert!(matches!(
        SnapshotCodec::encode_with_limits(
            &config,
            &neuron_graph,
            &BTreeMap::new(),
            1,
            neuron_limits
        ),
        Err(SnapshotError::ResourceLimitExceeded(
            "neuron allocator slot count"
        ))
    ));

    let mut synapse_graph = SparseGraph::new();
    let source = synapse_graph.add_neuron().unwrap();
    let first_target = synapse_graph.add_neuron().unwrap();
    let second_target = synapse_graph.add_neuron().unwrap();
    let first_synapse = synapse_graph
        .add_synapse(source, first_target, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    let second_synapse = synapse_graph
        .add_synapse(source, second_target, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    synapse_graph.remove_synapse(first_synapse).unwrap();
    synapse_graph.remove_synapse(second_synapse).unwrap();
    assert_eq!(synapse_graph.stats().synapse_count, 0);
    let synapse_limits = neuralcore::SnapshotLimits {
        max_neurons: 3,
        max_synapses: 1,
        ..neuralcore::SnapshotLimits::default()
    };
    assert!(matches!(
        SnapshotCodec::encode_with_limits(
            &config,
            &synapse_graph,
            &BTreeMap::new(),
            1,
            synapse_limits
        ),
        Err(SnapshotError::ResourceLimitExceeded(
            "synapse allocator slot count"
        ))
    ));
}

#[test]
fn snapshot_decode_enforces_synapse_and_pending_event_preflight_limits() {
    let config = CoreConfig::new("preflight-count-limits").unwrap();
    let (graph, ids) = graph_fixture();
    let models = lif_models(ids);
    let encoded = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();

    let synapse_limits = neuralcore::SnapshotLimits {
        max_synapses: 2,
        ..neuralcore::SnapshotLimits::default()
    };
    assert!(matches!(
        SnapshotCodec::decode_with_limits(&encoded, synapse_limits),
        Err(SnapshotError::ResourceLimitExceeded("synapse count"))
    ));

    let pending_event_limits = neuralcore::SnapshotLimits {
        max_pending_events: 1,
        ..neuralcore::SnapshotLimits::default()
    };
    assert!(matches!(
        SnapshotCodec::decode_with_limits(&encoded, pending_event_limits),
        Err(SnapshotError::ResourceLimitExceeded("pending event count"))
    ));
}

#[test]
fn snapshot_rejects_active_activation_continuation_but_allows_dropped_one() {
    let config = CoreConfig::new("continuation-guard").unwrap();
    let mut graph = SparseGraph::new();
    let seed = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.75, 2)
        .unwrap();
    let baseline_encoded = SnapshotCodec::encode(&config, &graph, &BTreeMap::new(), 1).unwrap();
    let regions: RegionAssignments = Arc::new(BTreeMap::new());
    let budget = ActivationBudget {
        max_step_advances_per_call: 0,
        ..ActivationBudget::default()
    };

    let continuation = match ActivationEngine::run(
        &mut graph,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspended activation"),
    };

    let error = SnapshotCodec::encode(&config, &graph, &BTreeMap::new(), 1).unwrap_err();
    assert!(matches!(
        error,
        SnapshotError::Graph(GraphSnapshotError::ActiveContinuation)
    ));

    drop(continuation);
    let encoded = SnapshotCodec::encode(&config, &graph, &BTreeMap::new(), 1).unwrap();
    let restored = SnapshotCodec::decode(&encoded).unwrap();
    assert_eq!(restored.graph.stats().pending_event_count, 1);

    let mut continuation_source = SnapshotCodec::decode(&baseline_encoded).unwrap().graph;
    let mut restored_target = SnapshotCodec::decode(&baseline_encoded).unwrap().graph;
    let stale_run_budget = ActivationBudget {
        max_step_advances_per_call: 0,
        ..ActivationBudget::default()
    };
    let stale_continuation = match ActivationEngine::run(
        &mut continuation_source,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        stale_run_budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspended activation"),
    };
    let neurons_before = restored_target.stats().neuron_count;
    let synapses_before = restored_target.stats().synapse_count;
    let events_before = restored_target.stats().pending_event_count;
    let step_before = restored_target.current_step();
    let failure = ActivationEngine::resume(
        &mut restored_target,
        *stale_continuation,
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        ActivationBudget {
            max_step_advances_per_call: 0,
            ..ActivationBudget::default()
        },
    )
    .unwrap_err();
    assert!(matches!(
        failure.kind,
        ActivationErrorKind::ContinuationGraphMismatch
    ));
    assert_eq!(restored_target.stats().neuron_count, neurons_before);
    assert_eq!(restored_target.stats().synapse_count, synapses_before);
    assert_eq!(restored_target.stats().pending_event_count, events_before);
    assert_eq!(restored_target.current_step(), step_before);
    drop(failure);
}

#[test]
fn snapshot_rejects_checksum_magic_length_and_trailing_data_corruption() {
    let config = CoreConfig::new("corruption").unwrap();
    let (graph, ids) = graph_fixture();
    let models = lif_models(ids);
    let encoded = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();

    let mut bad_magic = encoded.clone();
    bad_magic[0] ^= 0xff;
    assert!(matches!(
        SnapshotCodec::decode(&bad_magic),
        Err(SnapshotError::InvalidMagic)
    ));

    let mut bad_checksum = encoded.clone();
    let last = bad_checksum.len() - 1;
    bad_checksum[last] ^= 0x01;
    assert!(matches!(
        SnapshotCodec::decode(&bad_checksum),
        Err(SnapshotError::ChecksumMismatch)
    ));

    let truncated = encoded[..10].to_vec();
    assert!(matches!(
        SnapshotCodec::decode(&truncated),
        Err(SnapshotError::TruncatedHeader)
    ));

    let mut bad_length = encoded.clone();
    let declared_len = (encoded.len() - 62) as u64 + 1;
    bad_length[22..30].copy_from_slice(&declared_len.to_le_bytes());
    assert!(matches!(
        SnapshotCodec::decode(&bad_length),
        Err(SnapshotError::PayloadLengthMismatch)
    ));

    let mut truncated_payload = encoded.clone();
    truncated_payload.pop();
    assert!(matches!(
        SnapshotCodec::decode(&truncated_payload),
        Err(SnapshotError::PayloadLengthMismatch)
    ));

    let mut trailing = encoded;
    trailing.push(0);
    assert!(matches!(
        SnapshotCodec::decode(&trailing),
        Err(SnapshotError::TrailingData)
    ));
}

#[test]
fn snapshot_rejects_unsupported_versions_and_resource_limits() {
    let config = CoreConfig::new("version-limits").unwrap();
    let (graph, ids) = graph_fixture();
    let models = lif_models(ids);
    let encoded = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();

    let mut bad_format = encoded.clone();
    bad_format[10..12].copy_from_slice(&2u16.to_le_bytes());
    assert!(matches!(
        SnapshotCodec::decode(&bad_format),
        Err(SnapshotError::UnsupportedFormatVersion(2))
    ));

    let mut bad_schema = encoded.clone();
    bad_schema[12..14].copy_from_slice(&4u16.to_le_bytes());
    assert!(matches!(
        SnapshotCodec::decode(&bad_schema),
        Err(SnapshotError::UnsupportedSchemaVersion(4))
    ));

    let limits = neuralcore::SnapshotLimits {
        max_payload_bytes: 1,
        ..neuralcore::SnapshotLimits::default()
    };
    assert!(matches!(
        SnapshotCodec::encode_with_limits(&config, &graph, &models, 1, limits),
        Err(SnapshotError::ResourceLimitExceeded("payload bytes"))
    ));
}
