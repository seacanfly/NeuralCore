//! Deterministic selective sparse-activation demonstration.

use std::collections::BTreeMap;
use std::sync::Arc;

use neuralcore::{
    ActivationBudget, ActivationEngine, ActivationOutcome, AllowAllGate, SimStep, SparseGraph,
    SynapsePolarity, TopKPerRegionPolicy,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut graph = SparseGraph::new();
    let seed = graph.add_neuron()?;
    let b = graph.add_neuron()?;
    let c = graph.add_neuron()?;
    let d = graph.add_neuron()?;

    graph.add_synapse(seed, b, SynapsePolarity::Excitatory, 0.5, 1)?;
    graph.add_synapse(seed, c, SynapsePolarity::Excitatory, 0.25, 1)?;
    graph.add_synapse(b, d, SynapsePolarity::Excitatory, 0.75, 1)?;
    graph.add_synapse(c, d, SynapsePolarity::Excitatory, 0.5, 1)?;

    // The graph starts at completed step zero. M04 schedules the seed there.
    assert_eq!(graph.current_step(), SimStep::ZERO);
    let budget = ActivationBudget {
        max_depth: 8,
        max_events_per_step: 100,
        max_total_activations: 100,
        max_activations_per_region: 100,
        max_step_advances_per_call: 100,
    };
    let outcome = ActivationEngine::run(
        &mut graph,
        &[seed],
        &Arc::new(BTreeMap::new()),
        &TopKPerRegionPolicy::new(8),
        &AllowAllGate,
        budget,
    )?;

    let report = match outcome {
        ActivationOutcome::Completed(report) => *report,
        ActivationOutcome::Suspended { .. } => {
            return Err("demo unexpectedly suspended".into());
        }
    };

    for entry in &report.trace {
        println!(
            "neuron={:?} depth={} score_na={:?} decision={:?} reason={}",
            entry.neuron_id, entry.depth, entry.score_na, entry.decision, entry.reason_code
        );
    }
    let stats = report.stats;
    println!(
        "summary activated={} visited_nodes={} edges={} events={} full_graph_scans={} pending_events={} current_step={}",
        stats.activated,
        stats.visited_active_nodes,
        stats.processed_edges,
        stats.processed_events,
        stats.full_graph_scan_count,
        graph.stats().pending_event_count,
        graph.current_step().value()
    );
    Ok(())
}
