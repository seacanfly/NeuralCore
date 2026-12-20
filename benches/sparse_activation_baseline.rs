//! Informational sparse-activation scaling benchmark.
//!
//! Frozen workload: one 100-node reachable chain (99 edges), with either
//! 99,900 or 999,900 unrelated isolated neurons. Five repetitions per size.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::env;
#[cfg(target_os = "linux")]
use std::fs;
use std::process::Command;
use std::time::Instant;

use neuralcore::{
    ActivationBudget, ActivationEngine, ActivationOutcome, ActivationQualityMetrics, AllowAllGate,
    NeuronId, SparseGraph, SynapsePolarity, TopKPerRegionPolicy,
};

fn cpu_model() -> String {
    #[cfg(target_os = "linux")]
    if let Ok(contents) = fs::read_to_string("/proc/cpuinfo")
        && let Some(value) = contents.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            matches!(key.trim(), "model name" | "Hardware").then(|| value.trim().to_owned())
        })
    {
        return value;
    }
    #[cfg(windows)]
    if let Ok(output) = Command::new("powershell")
        .args([
            "-NoProfile",
            "-Command",
            "Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name",
        ])
        .output()
        && output.status.success()
        && let value = String::from_utf8_lossy(&output.stdout).trim().to_owned()
        && !value.is_empty()
    {
        return value;
    }
    if let Ok(value) = env::var("PROCESSOR_IDENTIFIER")
        && !value.trim().is_empty()
    {
        return value;
    }
    "unavailable".to_owned()
}

fn tool_version(environment_key: &str, command: &str) -> String {
    if let Ok(value) = env::var(environment_key) {
        return value;
    }
    Command::new(command)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unavailable".to_owned())
}

fn peak_working_set_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let status = fs::read_to_string("/proc/self/status").ok()?;
        let kb = status.lines().find_map(|line| {
            let value = line.strip_prefix("VmHWM:")?.split_whitespace().next()?;
            value.parse::<u64>().ok()
        })?;
        return kb.checked_mul(1024);
    }
    #[cfg(windows)]
    {
        let script = format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id());
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", &script])
            .output()
            .ok()?;
        return String::from_utf8_lossy(&output.stdout).trim().parse().ok();
    }
    #[allow(unreachable_code)]
    None
}

struct FixtureMeasurement {
    visited_nodes: usize,
    processed_edges: usize,
    processed_events: usize,
    activated: usize,
    inhibited: usize,
    budget_truncated: usize,
    recall_at_k: f64,
    false_activation_rate: f64,
    fixture_build_us: u128,
    activation_us: u128,
    peak_working_set_bytes: Option<u64>,
}

fn run_fixture(total_neurons: usize) -> FixtureMeasurement {
    let build_started = Instant::now();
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
    let fixture_build_elapsed = build_started.elapsed().as_micros();
    let activation_started = Instant::now();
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
        &Arc::new(BTreeMap::new()),
        &TopKPerRegionPolicy::new(100),
        &AllowAllGate,
        budget,
    )
    .expect("activation benchmark run")
    {
        ActivationOutcome::Completed(report) => *report,
        ActivationOutcome::Suspended { .. } => panic!("fixture should complete"),
    };
    let activation_elapsed = activation_started.elapsed().as_micros();
    let metrics = ActivationQualityMetrics::calculate(&report, &relevant, total_neurons - 100);

    assert_eq!(report.stats.visited_active_nodes, 100);
    assert_eq!(report.stats.processed_edges, 99);
    assert_eq!(report.stats.processed_events, 99);
    assert_eq!(report.stats.full_graph_scan_count, 0);
    assert_eq!(metrics.recall_at_k, Some(1.0));
    assert_eq!(metrics.false_activation_rate, Some(0.0));
    FixtureMeasurement {
        visited_nodes: report.stats.visited_active_nodes,
        processed_edges: report.stats.processed_edges,
        processed_events: report.stats.processed_events,
        activated: report.stats.activated,
        inhibited: report.stats.inhibited,
        budget_truncated: report.stats.budget_truncated,
        recall_at_k: metrics.recall_at_k.unwrap(),
        false_activation_rate: metrics.false_activation_rate.unwrap(),
        fixture_build_us: fixture_build_elapsed,
        activation_us: activation_elapsed,
        peak_working_set_bytes: peak_working_set_bytes(),
    }
}

fn main() {
    println!(
        "environment os={} arch={} cpu_model={} rustc_version={} cargo_version={}",
        env::consts::OS,
        env::consts::ARCH,
        cpu_model(),
        tool_version("NEURALCORE_RUSTC_VERSION", "rustc"),
        tool_version("NEURALCORE_CARGO_VERSION", "cargo")
    );
    for (label, total) in [("base", 100_000), ("noise_x10", 1_000_000)] {
        let mut build_elapsed = Vec::new();
        let mut activation_elapsed = Vec::new();
        let mut result = None;
        let mut peak = None;
        for repetition in 1..=5 {
            let measurement = run_fixture(total);
            build_elapsed.push(measurement.fixture_build_us);
            activation_elapsed.push(measurement.activation_us);
            peak = match (peak, measurement.peak_working_set_bytes) {
                (Some(current), Some(next)) => Some(current.max(next)),
                (None, value) | (value, None) => value,
            };
            println!(
                "run fixture={} repetition={} fixture_build_us={} activation_us={} peak_working_set_bytes={}",
                label,
                repetition,
                measurement.fixture_build_us,
                measurement.activation_us,
                measurement
                    .peak_working_set_bytes
                    .map_or_else(|| "unavailable".to_owned(), |v| v.to_string())
            );
            result = Some(measurement);
        }
        build_elapsed.sort_unstable();
        activation_elapsed.sort_unstable();
        let measurement = result.expect("five repetitions");
        println!(
            "summary fixture={} total_neurons={} reachable_nodes=100 isolated_nodes={} visited_nodes={} processed_edges={} processed_events={} activated={} inhibited={} budget_truncated={} recall_at_k={:.3} false_activation_rate={:.6} median_fixture_build_us={} median_activation_us={} peak_working_set_bytes={}",
            label,
            total,
            total - 100,
            measurement.visited_nodes,
            measurement.processed_edges,
            measurement.processed_events,
            measurement.activated,
            measurement.inhibited,
            measurement.budget_truncated,
            measurement.recall_at_k,
            measurement.false_activation_rate,
            build_elapsed[2],
            activation_elapsed[2],
            peak.map_or_else(|| "unavailable".to_owned(), |v| v.to_string())
        );
    }
}
