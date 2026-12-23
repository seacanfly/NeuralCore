use std::collections::BTreeMap;

use neuralcore::{
    CoreConfig, HebbianConfig, HebbianEngine, HomeostasisConfig, HomeostasisEngine,
    LearningEventLog, PlasticityCoordinator, PlasticityMode, SimStep, SnapshotCodec, SparseGraph,
    StdpConfig, StdpEngine, SynapsePolarity,
};

#[test]
fn hc_021_snapshot_v3_round_trips_mid_window_plasticity_state() {
    let config = CoreConfig::new("plasticity-snapshot").unwrap();
    let mut graph = SparseGraph::new();
    let source = graph.add_neuron().unwrap();
    let target = graph.add_neuron().unwrap();
    graph
        .add_synapse(source, target, SynapsePolarity::Excitatory, 1.0, 1)
        .unwrap();

    let homeostasis =
        HomeostasisEngine::new(HomeostasisConfig::default(), vec![source, target], &graph).unwrap();
    let mut coordinator = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &graph,
        Some(
            StdpEngine::new(StdpConfig {
                a_plus_na: 0.1,
                a_minus_na: 0.1,
                tau_pre_steps: 10.0,
                tau_post_steps: 10.0,
                w_min_na: 0.0,
                w_max_na: 2.0,
            })
            .unwrap(),
        ),
        Some(
            HebbianEngine::new(HebbianConfig {
                eta: 0.1,
                w_max_na: 2.0,
            })
            .unwrap(),
        ),
        Some(homeostasis),
        LearningEventLog::new(32).unwrap(),
    )
    .unwrap();

    coordinator
        .process_step(&mut graph, SimStep::ZERO, &[source])
        .unwrap();
    graph.drain_due(SimStep::new(1)).unwrap();
    let expected = coordinator.snapshot();

    let encoded = SnapshotCodec::encode_current_with_plasticity(
        &config,
        &graph,
        &BTreeMap::new(),
        7,
        Some(&coordinator),
    )
    .unwrap();
    assert_eq!(&encoded[12..14], &[3, 0]);

    let restored = SnapshotCodec::decode(&encoded).unwrap();
    assert_eq!(restored.generation, 7);
    assert_eq!(restored.plasticity.as_ref().unwrap().snapshot(), expected);
}

#[test]
fn hc_035_current_encoder_writes_v3_without_optional_plasticity() {
    let config = CoreConfig::new("plasticity-absent").unwrap();
    let graph = SparseGraph::new();
    let encoded = SnapshotCodec::encode_current(&config, &graph, &BTreeMap::new(), 1).unwrap();
    assert_eq!(&encoded[12..14], &[3, 0]);

    let restored = SnapshotCodec::decode(&encoded).unwrap();
    assert!(restored.plasticity.is_none());
}
