//! Informational sparse-activation scaling benchmark.
//!
//! Frozen workload: one 100-node reachable chain (99 edges), with either
//! 99,900 or 999,900 unrelated isolated neurons. Five repetitions per size.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use neuralcore::{
    ActivationBudget, ActivationEngine, ActivationOutcome, ActivationQualityMetrics, AllowAllGate,
    NeuronId, SparseGraph, SynapsePolarity, TopKPerRegionPolicy,
};

fn run_fixture(total_neurons: usize) -> (usize, usize, usize, f64, f64, u128) {
    let started = Instant::now();
    let mut graph = SparseGraph::new();
    let mut neurons: Vec<NeuronId> = Vec::with_capacity(total_neurons);
    for _ in 0..total_neurons {
        neurons.push(graph.add_neuron().expect("fixture neuron"));
    }
    for index in 0..99 {
        graph
            .add_synapse(
                neurons[index],
                neurons[index + 1],
                SynapsePolarity::Excitatory,
                0.5,
                1,
            )
            .expect("chain edge");
    }

    let relevant: BTreeSet<_> = neurons[1..100].iter().copied().collect();
    let budget = ActivationBudget {
        max_depth: 100,
        max_events_per_step: 100,
        max_total_activations: 100,
        max_activations_per_region: 100,
        max_step_advances_per_call: 200,
    };
    let report = match ActivationEngine::run(
        &mut graph,
        &[neurons[0]],
        &BTreeMap::new(),
        &TopKPerRegionPolicy::new(100),
        &AllowAllGate,
        budget,
    )
    .expect("activation benchmark run")
    {
        ActivationOutcome::Completed(report) => *report,
        ActivationOutcome::Suspended { .. } => panic!("fixture should complete"),
    };
    let metrics = ActivationQualityMetrics::calculate(&report, &relevant, total_neurons - 100);
    let elapsed = started.elapsed().as_micros();

    assert_eq!(report.stats.visited_active_nodes, 100);
    assert_eq!(report.stats.processed_edges, 99);
    assert_eq!(report.stats.processed_events, 99);
    assert_eq!(report.stats.full_graph_scan_count, 0);
    assert_eq!(metrics.recall_at_k, Some(1.0));
    assert_eq!(metrics.false_activation_rate, Some(0.0));
    (
        report.stats.visited_active_nodes,
        report.stats.processed_edges,
        report.stats.activated,
        metrics.recall_at_k.unwrap(),
        metrics.false_activation_rate.unwrap(),
        elapsed,
    )
}

fn main() {
    for (label, total) in [("base", 100_000), ("noise_x10", 1_000_000)] {
        let mut elapsed = Vec::new();
        let mut result = None;
        for _ in 0..5 {
            let measurement = run_fixture(total);
            elapsed.push(measurement.5);
            result = Some(measurement);
        }
        elapsed.sort_unstable();
        let measurement = result.expect("five repetitions");
        println!(
            "fixture={} total_neurons={} visited_nodes={} processed_edges={} activated={} recall_at_k={:.3} false_activation_rate={:.6} median_us={}",
            label,
            total,
            measurement.0,
            measurement.1,
            measurement.2,
            measurement.3,
            measurement.4,
            elapsed[2]
        );
    }
}
