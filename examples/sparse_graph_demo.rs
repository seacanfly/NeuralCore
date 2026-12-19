//! Deterministic sparse-graph event propagation demonstration.

use neuralcore::{SimStep, SparseGraph, SynapsePolarity};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut graph = SparseGraph::new();
    let a = graph.add_neuron()?;
    let b = graph.add_neuron()?;
    let c = graph.add_neuron()?;
    let d = graph.add_neuron()?;

    graph.add_synapse(a, b, SynapsePolarity::Excitatory, 0.5, 2)?;
    graph.add_synapse(a, c, SynapsePolarity::Inhibitory, 0.25, 1)?;
    graph.add_synapse(b, d, SynapsePolarity::Excitatory, 0.75, 1)?;
    graph.add_synapse(c, d, SynapsePolarity::Inhibitory, 0.125, 2)?;

    graph.drain_due(SimStep::new(1))?;
    let scheduled = graph.schedule_spike(a, SimStep::new(1))?;
    println!("step=1 source=A scheduled={}", scheduled.len());

    let step_two = graph.drain_due(SimStep::new(2))?;
    print_events(2, &step_two);
    graph.schedule_spike(c, SimStep::new(2))?;

    let step_three = graph.drain_due(SimStep::new(3))?;
    print_events(3, &step_three);
    graph.schedule_spike(b, SimStep::new(3))?;

    let step_four = graph.drain_due(SimStep::new(4))?;
    print_events(4, &step_four);

    let stats = graph.stats();
    println!(
        "summary neurons={} synapses={} pending_events={} current_step={}",
        stats.neuron_count,
        stats.synapse_count,
        stats.pending_event_count,
        graph.current_step().value()
    );
    Ok(())
}

fn print_events(step: u64, events: &[neuralcore::DeliveredSynapticEvent]) {
    for event in events {
        println!(
            "step={} event={} source={:?} target={:?} synapse={:?} current_na={:.3}",
            step,
            event.event_id,
            event.source,
            event.target,
            event.synapse_id,
            event.signed_current_na
        );
    }
}
