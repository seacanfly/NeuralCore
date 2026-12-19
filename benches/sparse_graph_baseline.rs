//! Dependency-free informational benchmark for sparse graph construction and delivery.

use std::error::Error;
use std::process::Command;
use std::time::Instant;

use neuralcore::{NeuronId, SimStep, SparseGraph, SynapsePolarity};

const REPETITIONS: usize = 5;
const DRAIN_STEPS: u64 = 100;
const LAST_SPIKE_STEP: u64 = 92;
const OUTGOING_OFFSETS: usize = 5;

#[derive(Debug)]
struct Measurement {
    build_ms: f64,
    propagation_ms: f64,
    scheduled_events: usize,
    delivered_events: usize,
    pending_events: usize,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("benchmark=sparse_graph_baseline");
    println!(
        "os={} arch={} cpu={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu_model()
    );
    println!("rustc={}", command_version("rustc"));
    println!("cargo={}", command_version("cargo"));
    println!(
        "repetitions={REPETITIONS} drain_steps={DRAIN_STEPS} last_spike_step={LAST_SPIKE_STEP}"
    );

    for neuron_count in [1_000_usize, 10_000_usize] {
        let mut measurements = Vec::with_capacity(REPETITIONS);
        for _ in 0..REPETITIONS {
            measurements.push(run_once(neuron_count)?);
        }

        let build_medians: Vec<_> = measurements.iter().map(|item| item.build_ms).collect();
        let propagation_medians: Vec<_> = measurements
            .iter()
            .map(|item| item.propagation_ms)
            .collect();
        let median_build_ms = median(build_medians);
        let median_propagation_ms = median(propagation_medians);
        let scheduled = measurements[0].scheduled_events;
        let delivered = measurements[0].delivered_events;
        let pending = measurements[0].pending_events;
        let events_per_second = if median_propagation_ms > 0.0 {
            delivered as f64 / (median_propagation_ms / 1_000.0)
        } else {
            0.0
        };

        println!(
            "fixture=ring_offsets neurons={} synapses={} scheduled_events={} delivered_events={} pending_events={} median_build_ms={:.3} median_propagation_ms={:.3} delivered_events_per_second={:.0} peak_working_set_bytes={}",
            neuron_count,
            neuron_count * OUTGOING_OFFSETS,
            scheduled,
            delivered,
            pending,
            median_build_ms,
            median_propagation_ms,
            events_per_second,
            peak_working_set_bytes()
                .map_or_else(|| "unavailable".to_owned(), |bytes| bytes.to_string())
        );
    }

    println!("note=informational_only_no_performance_threshold");
    Ok(())
}

fn run_once(neuron_count: usize) -> Result<Measurement, Box<dyn Error>> {
    let build_started = Instant::now();
    let (mut graph, neurons) = build_fixture(neuron_count)?;
    let build_ms = build_started.elapsed().as_secs_f64() * 1_000.0;

    let propagation_started = Instant::now();
    let mut scheduled_events = 0;
    let mut delivered_events = 0;

    for step in 1..=DRAIN_STEPS {
        let delivered = graph.drain_due(SimStep::new(step))?;
        delivered_events += delivered.len();

        if step <= LAST_SPIKE_STEP && step.is_multiple_of(4) {
            for source in neurons.iter().step_by(20).copied() {
                scheduled_events += graph.schedule_spike(source, SimStep::new(step))?.len();
            }
        }
    }

    let propagation_ms = propagation_started.elapsed().as_secs_f64() * 1_000.0;
    let pending_events = graph.stats().pending_event_count;
    if scheduled_events != delivered_events || pending_events != 0 {
        return Err(std::io::Error::other(format!(
            "benchmark fixture mismatch: scheduled={scheduled_events}, delivered={delivered_events}, pending={pending_events}"
        ))
        .into());
    }

    Ok(Measurement {
        build_ms,
        propagation_ms,
        scheduled_events,
        delivered_events,
        pending_events,
    })
}

fn build_fixture(neuron_count: usize) -> Result<(SparseGraph, Vec<NeuronId>), Box<dyn Error>> {
    let mut graph = SparseGraph::new();
    let mut neurons = Vec::with_capacity(neuron_count);
    for _ in 0..neuron_count {
        neurons.push(graph.add_neuron()?);
    }

    for source_index in 0..neuron_count {
        for offset in 1..=OUTGOING_OFFSETS {
            let target_index = (source_index + offset) % neuron_count;
            let weight = (((source_index * 7 + offset * 3) % 100) + 1) as f64 / 100.0;
            let polarity = if (source_index + offset).is_multiple_of(2) {
                SynapsePolarity::Excitatory
            } else {
                SynapsePolarity::Inhibitory
            };
            let delay_steps = (1 + ((source_index + offset) % 8)) as u32;
            graph.add_synapse(
                neurons[source_index],
                neurons[target_index],
                polarity,
                weight,
                delay_steps,
            )?;
        }
    }

    Ok((graph, neurons))
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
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
                    value
                        .split_once(':')
                        .map(|(_, name)| name.trim().to_owned())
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
    String::from_utf8_lossy(&output.stdout)
        .trim()
        .parse::<u64>()
        .ok()
}

#[cfg(not(any(target_os = "linux", windows)))]
fn peak_working_set_bytes() -> Option<u64> {
    None
}
