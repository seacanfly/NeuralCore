use std::collections::{BTreeMap, BTreeSet};

use neuralcore::{
    CoreConfig, LifNeuron, LifParameters, NeuronModel, SimStep, SnapshotCodec, SnapshotLimits,
    SnapshotStore, SparseGraph, SynapsePolarity,
};
use sha2::{Digest, Sha256};

const BASE_SEED: u64 = 0x4E4353304D303532;
const FIXTURE_COUNT: usize = 100;
const CONTINUATION_STEPS: usize = 8;

struct SplitMix64 {
    state: u64,
}

impl SplitMix64 {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E3779B97F4A7C15);
        let mut value = self.state;
        value = (value ^ (value >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94D049BB133111EB);
        value ^ (value >> 31)
    }
}

fn canonical_parameters() -> LifParameters {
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

fn build_fixture(
    fixture_index: usize,
) -> (
    CoreConfig,
    SparseGraph,
    BTreeMap<neuralcore::NeuronId, LifNeuron>,
    Vec<neuralcore::NeuronId>,
    SplitMix64,
) {
    let mut rng = SplitMix64::new(BASE_SEED ^ fixture_index as u64);
    let neuron_count = 1 + (rng.next_u64() % 24) as usize;
    let config = CoreConfig::new(format!("m05-002-fixture-{fixture_index}")).unwrap();
    let mut graph = SparseGraph::new();
    let mut ids = Vec::with_capacity(neuron_count);
    for _ in 0..neuron_count {
        ids.push(graph.add_neuron().unwrap());
    }

    let requested_synapses = (rng.next_u64() % 49) as usize;
    let mut directed_pairs = BTreeSet::new();
    for _ in 0..requested_synapses {
        let mut accepted = None;
        for _ in 0..128 {
            let source = (rng.next_u64() % neuron_count as u64) as usize;
            let target = (rng.next_u64() % neuron_count as u64) as usize;
            if source != target && directed_pairs.insert((source, target)) {
                accepted = Some((source, target));
                break;
            }
        }
        let Some((source, target)) = accepted else {
            break;
        };
        let polarity = if rng.next_u64() & 1 == 0 {
            SynapsePolarity::Excitatory
        } else {
            SynapsePolarity::Inhibitory
        };
        let weight = (100 + rng.next_u64() % 9901) as f64 / 10_000.0;
        let delay = 1 + (rng.next_u64() % 5) as u32;
        graph
            .add_synapse(ids[source], ids[target], polarity, weight, delay)
            .unwrap();
    }

    let pending_count = (rng.next_u64() % (neuron_count.min(10) as u64 + 1)) as usize;
    let mut pending_sources = BTreeSet::new();
    for _ in 0..pending_count {
        for _ in 0..128 {
            let source = (rng.next_u64() % neuron_count as u64) as usize;
            if pending_sources.insert(source) {
                graph.schedule_spike(ids[source], SimStep::ZERO).unwrap();
                break;
            }
        }
    }

    let parameters = canonical_parameters();
    let mut models = BTreeMap::new();
    for id in &ids {
        models.insert(*id, LifNeuron::new(parameters, -65.0, 0.0).unwrap());
    }
    (config, graph, models, ids, rng)
}

fn build_external_currents(rng: &mut SplitMix64, neuron_count: usize) -> Vec<Vec<f64>> {
    (0..CONTINUATION_STEPS)
        .map(|_| {
            (0..neuron_count)
                .map(|_| {
                    let signed = (rng.next_u64() % 2001) as i64 - 1000;
                    signed as f64 / 100.0
                })
                .collect()
        })
        .collect()
}

fn continue_one_step(
    graph: &mut SparseGraph,
    models: &mut BTreeMap<neuralcore::NeuronId, LifNeuron>,
    ids: &[neuralcore::NeuronId],
    step: usize,
    external_currents: &[f64],
) -> Vec<neuralcore::DeliveredSynapticEvent> {
    let delivered = graph.drain_due(SimStep::new(step as u64)).unwrap();
    let mut currents = external_currents.to_vec();
    for event in &delivered {
        let target_index = ids.iter().position(|id| *id == event.target).unwrap();
        currents[target_index] += event.signed_current_na;
    }
    for (index, id) in ids.iter().enumerate() {
        let report = models.get_mut(id).unwrap().step(currents[index]).unwrap();
        if report.spike.is_some() {
            graph.schedule_spike(*id, graph.current_step()).unwrap();
        }
    }
    delivered
}

#[test]
fn one_hundred_frozen_seed_fixtures_round_trip_and_continue_identically() {
    for fixture_index in 0..FIXTURE_COUNT {
        let (config, mut graph, mut models, ids, mut rng) = build_fixture(fixture_index);
        let external_currents = build_external_currents(&mut rng, ids.len());
        let directory = tempfile::tempdir().unwrap();
        let store = SnapshotStore::open(directory.path(), SnapshotLimits::default()).unwrap();

        let expected_initial = SnapshotCodec::encode_current(&config, &graph, &models, 1).unwrap();
        let legacy_initial = SnapshotCodec::encode(&config, &graph, &models, 1).unwrap();
        let migrated = SnapshotCodec::migrate_to_current(
            &legacy_initial,
            SnapshotLimits::default(),
        )
        .unwrap();
        assert_eq!(
            migrated.bytes, expected_initial,
            "fixture {fixture_index}: migrated v1 bytes must equal the current-schema reference"
        );
        let migrated_network = SnapshotCodec::decode(&migrated.bytes).unwrap();
        let mut migrated_graph = migrated_network.graph;
        let mut migrated_models = migrated_network.lif_neurons;

        let first_commit = store.save(&config, &graph, &models).unwrap();
        assert_eq!(first_commit.generation, 1, "fixture {fixture_index}");
        assert_eq!(first_commit.slot, neuralcore::SnapshotSlot::A);
        assert_eq!(
            first_commit.envelope_sha256,
            <[u8; 32]>::from(Sha256::digest(&expected_initial))
        );

        let loaded = store.load().unwrap().unwrap();
        assert_eq!(loaded.envelope_sha256, first_commit.envelope_sha256);
        assert_eq!(loaded.network.config, config);
        assert_eq!(loaded.network.graph.stats(), graph.stats());
        assert_eq!(loaded.network.graph.current_step(), graph.current_step());
        assert_eq!(
            loaded.recovery.selected_slot,
            Some(neuralcore::SnapshotSlot::A)
        );

        let mut restored_graph = loaded.network.graph;
        let mut restored_models = loaded.network.lif_neurons;
        for step in 1..=CONTINUATION_STEPS {
            let expected_events = continue_one_step(
                &mut graph,
                &mut models,
                &ids,
                step,
                &external_currents[step - 1],
            );
            let actual_events = continue_one_step(
                &mut restored_graph,
                &mut restored_models,
                &ids,
                step,
                &external_currents[step - 1],
            );
            let migrated_events = continue_one_step(
                &mut migrated_graph,
                &mut migrated_models,
                &ids,
                step,
                &external_currents[step - 1],
            );
            assert_eq!(
                actual_events, expected_events,
                "store-restored fixture {fixture_index}, step {step}"
            );
            assert_eq!(
                migrated_events, expected_events,
                "migrated fixture {fixture_index}, step {step}"
            );
            assert_eq!(
                restored_graph.stats(),
                graph.stats(),
                "fixture {fixture_index}, step {step}"
            );
            assert_eq!(
                restored_graph.current_step(),
                graph.current_step(),
                "fixture {fixture_index}, step {step}"
            );
            let expected_state =
                SnapshotCodec::encode_current(&config, &graph, &models, 1).unwrap();
            let actual_state =
                SnapshotCodec::encode_current(&config, &restored_graph, &restored_models, 1)
                    .unwrap();
            let migrated_state =
                SnapshotCodec::encode_current(&config, &migrated_graph, &migrated_models, 1)
                    .unwrap();
            assert_eq!(
                actual_state, expected_state,
                "full authoritative store continuation state differs: fixture {fixture_index}, step {step}"
            );
            assert_eq!(
                migrated_state, expected_state,
                "full authoritative migrated continuation state differs: fixture {fixture_index}, step {step}"
            );
        }

        let expected_generation_two =
            SnapshotCodec::encode_current(&config, &graph, &models, 2).unwrap();
        let actual_generation_two =
            SnapshotCodec::encode_current(&config, &restored_graph, &restored_models, 2).unwrap();
        assert_eq!(actual_generation_two, expected_generation_two);
        let second_commit = store.save(&config, &graph, &models).unwrap();
        assert_eq!(second_commit.generation, 2, "fixture {fixture_index}");
        assert_eq!(second_commit.slot, neuralcore::SnapshotSlot::B);
        assert_eq!(
            second_commit.envelope_sha256,
            <[u8; 32]>::from(Sha256::digest(&expected_generation_two))
        );
        let final_load = store.load().unwrap().unwrap();
        assert_eq!(final_load.network.generation, 2);
        assert_eq!(final_load.slot, neuralcore::SnapshotSlot::B);
        assert_eq!(final_load.envelope_sha256, second_commit.envelope_sha256);
    }
}
