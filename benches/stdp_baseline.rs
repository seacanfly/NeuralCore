//! Informational deterministic benchmark for pair-based STDP.

use std::error::Error;
use std::process::Command;
use std::time::Instant;

use neuralcore::{SimStep, SparseGraph, StdpConfig, StdpEngine, SynapsePolarity};
use sha2::{Digest, Sha256};

const WARMUP_STEPS: usize = 5;
const MEASURED_STEPS: usize = 100;

struct Fixture {
    graph: SparseGraph,
    neurons: Vec<neuralcore::NeuronId>,
    spikes: Vec<neuralcore::NeuronId>,
    topology_sha256: String,
    event_sha256: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("benchmark=stdp_baseline");
    println!(
        "os={} arch={} cpu={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu_model()
    );
    println!("rustc={}", command_version("rustc"));
    println!("cargo={}", command_version("cargo"));
    println!("warmup_steps={WARMUP_STEPS} measured_steps={MEASURED_STEPS}");

    for synapse_count in [1_000_usize, 10_000, 100_000] {
        for density_percent in [1_usize, 10, 50] {
            let mut fixture = build_fixture(synapse_count, density_percent)?;
            let mut engine = StdpEngine::new(StdpConfig {
                a_plus_na: 0.001,
                a_minus_na: 0.001,
                tau_pre_steps: 20.0,
                tau_post_steps: 25.0,
                w_min_na: 0.0,
                w_max_na: 2.0,
            })?;

            for _ in 0..WARMUP_STEPS {
                step(&mut fixture, &mut engine)?;
            }

            let mut latencies = Vec::with_capacity(MEASURED_STEPS);
            let mut total_updates = 0_usize;
            for _ in 0..MEASURED_STEPS {
                let started = Instant::now();
                let report = step(&mut fixture, &mut engine)?;
                latencies.push(started.elapsed().as_secs_f64() * 1_000.0);
                total_updates += report;
            }
            let p50_ms = percentile(&mut latencies.clone(), 0.50);
            let p95_ms = percentile(&mut latencies, 0.95);
            let throughput = if p50_ms > 0.0 {
                total_updates as f64 / (p50_ms / 1_000.0 * MEASURED_STEPS as f64)
            } else {
                0.0
            };
            let stats = fixture.graph.stats();
            let all_synapses_bounded = fixture
                .neurons
                .iter()
                .flat_map(|neuron| fixture.graph.outgoing_synapses(*neuron).unwrap())
                .all(|synapse| {
                    synapse.weight_na.is_finite() && (0.0..=2.0).contains(&synapse.weight_na)
                });
            let traces_finite = engine.snapshot().traces.iter().all(|trace| {
                trace.pre_trace.is_finite() && trace.post_trace.is_finite()
            });
            if !all_synapses_bounded || !traces_finite || stats.synapse_count != synapse_count {
                return Err(std::io::Error::other("STDP benchmark invariant failed").into());
            }

            println!(
                "fixture=ring2 synapses={} neurons={} density_percent={} spikes_per_step={} topology_sha256={} event_sha256={} p50_step_ms={:.6} p95_step_ms={:.6} updates_per_second={:.0} total_updates={} peak_working_set_bytes={}",
                synapse_count,
                fixture.neurons.len(),
                density_percent,
                fixture.spikes.len(),
                fixture.topology_sha256,
                fixture.event_sha256,
                p50_ms,
                p95_ms,
                throughput,
                total_updates,
                peak_working_set_bytes()
                    .map_or_else(|| "unavailable".to_owned(), |bytes| bytes.to_string())
            );
        }
    }

    println!("note=informational_only_no_performance_threshold");
    Ok(())
}

fn build_fixture(
    synapse_count: usize,
    density_percent: usize,
) -> Result<Fixture, Box<dyn Error>> {
    let neuron_count = synapse_count / 2;
    let mut graph = SparseGraph::new();
    let mut neurons = Vec::with_capacity(neuron_count);
    for _ in 0..neuron_count {
        neurons.push(graph.add_neuron()?);
    }

    let mut topology = Sha256::new();
    for source_index in 0..neuron_count {
        for offset in [1_usize, 2] {
            let target_index = (source_index + offset) % neuron_count;
            let weight = (((source_index * 17 + offset * 13) % 100) + 1) as f64 / 100.0;
            let polarity = if (source_index + offset).is_multiple_of(2) {
                SynapsePolarity::Excitatory
            } else {
                SynapsePolarity::Inhibitory
            };
            let delay = (1 + (source_index + offset) % 8) as u32;
            let id = graph.add_synapse(
                neurons[source_index],
                neurons[target_index],
                polarity,
                weight,
                delay,
            )?;
            for value in [
                id.slot(),
                id.generation(),
                neurons[source_index].slot(),
                neurons[source_index].generation(),
                neurons[target_index].slot(),
                neurons[target_index].generation(),
                delay,
            ] {
                topology.update(value.to_le_bytes());
            }
            topology.update([match polarity {
                SynapsePolarity::Excitatory => 1,
                SynapsePolarity::Inhibitory => 2,
            }]);
            topology.update(weight.to_bits().to_le_bytes());
        }
    }

    let spike_count = (neuron_count * density_percent / 100).max(1);
    let spikes = neurons.iter().take(spike_count).copied().collect::<Vec<_>>();
    let mut event = Sha256::new();
    for neuron in &spikes {
        event.update(neuron.slot().to_le_bytes());
        event.update(neuron.generation().to_le_bytes());
    }

    Ok(Fixture {
        graph,
        neurons,
        spikes,
        topology_sha256: hex_digest(&topology.finalize()),
        event_sha256: hex_digest(&event.finalize()),
    })
}

fn step(
    fixture: &mut Fixture,
    engine: &mut StdpEngine,
) -> Result<usize, Box<dyn Error>> {
    let current = fixture.graph.current_step();
    for source in &fixture.spikes {
        fixture.graph.schedule_spike(*source, current)?;
    }
    let report = engine.process_step(&mut fixture.graph, current, &fixture.spikes)?;
    fixture.graph.drain_due(current.checked_add(1).ok_or_else(|| std::io::Error::other("simulation step overflow"))?)?;
    Ok(report.weight_updates.len())
}

fn hex_digest(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn percentile(values: &mut [f64], percentile: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let index = ((values.len() - 1) as f64 * percentile).ceil() as usize;
    values[index]
}

fn command_version(command: &str) -> String {
    Command::new(command)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_else(|| "unavailable".to_owned())
}

#[cfg(target_os = "linux")]
fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                line.strip_prefix("model name").and_then(|value| {
                    value.split_once(':').map(|(_, name)| name.trim().to_owned())
                })
            })
        })
        .unwrap_or_else(|| "unavailable".to_owned())
}

#[cfg(windows)]
fn cpu_model() -> String {
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unavailable".to_owned())
}

#[cfg(not(any(target_os = "linux", windows)))]
fn cpu_model() -> String {
    "unavailable".to_owned()
}

#[cfg(target_os = "linux")]
fn peak_working_set_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let value = status.lines().find_map(|line| {
        let rest = line.strip_prefix("VmHWM:")?;
        rest.split_whitespace().next()?.parse::<u64>().ok()
    })?;
    value.checked_mul(1024)
}

#[cfg(windows)]
fn peak_working_set_bytes() -> Option<u64> {
    let command = format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id());
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &command])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout).trim().parse::<u64>().ok()
}

#[cfg(not(any(target_os = "linux", windows)))]
fn peak_working_set_bytes() -> Option<u64> {
    None
}
