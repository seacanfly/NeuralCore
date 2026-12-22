//! Deterministic informational benchmark for pair-based STDP.

use std::error::Error;
use std::process::Command;
use std::time::Instant;

use neuralcore::{SimStep, SparseGraph, StdpConfig, StdpEngine, SynapsePolarity};
use sha2::{Digest, Sha256};

const SEED: u64 = 0x5354_4450;
const WARMUP_STEPS: u64 = 5;
const MEASURED_STEPS: u64 = 100;
const TOTAL_STEPS: u64 = WARMUP_STEPS + MEASURED_STEPS;

struct Fixture {
    graph: SparseGraph,
    neurons: Vec<neuralcore::NeuronId>,
    density_percent: usize,
    fixture_sha256: String,
    topology_sha256: String,
    spike_event_count: usize,
}

struct RunResult {
    p50_ms: f64,
    p95_ms: f64,
    measured_events: usize,
    measured_duration_seconds: f64,
    final_state_sha256: String,
    final_trace_count: usize,
    final_topology_sha256: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("benchmark=stdp_baseline");
    println!(
        "os={} arch={} cpu={} total_ram_bytes={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu_model(),
        total_ram_bytes().map_or_else(|| "unavailable".to_owned(), |bytes| bytes.to_string())
    );
    println!("rustc={}", command_version("rustc"));
    println!("cargo={}", command_version("cargo"));
    println!("seed={SEED} warmup_steps={WARMUP_STEPS} measured_steps={MEASURED_STEPS}");

    for synapses in [1_000_usize, 10_000, 100_000] {
        for density in [1_usize, 10, 50] {
            let first = run_fixture(synapses, density)?;
            let second = run_fixture(synapses, density)?;
            if first.final_state_sha256 != second.final_state_sha256 {
                return Err(std::io::Error::other(
                    "same-platform final-state replay digest mismatch",
                )
                .into());
            }
            if first.final_topology_sha256 != second.final_topology_sha256 {
                return Err(
                    std::io::Error::other("same-platform topology replay digest mismatch").into(),
                );
            }
            let fixture = build_fixture(synapses, density)?;
            if fixture.fixture_sha256 != expected_fixture_hash(synapses, density)
                || fixture.spike_event_count != expected_event_count(synapses, density)
            {
                return Err(std::io::Error::other(format!(
                    "frozen fixture mismatch: synapses={synapses} density={density}% events={} sha256={}",
                    fixture.spike_event_count, fixture.fixture_sha256
                )).into());
            }
            let event_throughput = if first.measured_duration_seconds > 0.0 {
                first.measured_events as f64 / first.measured_duration_seconds
            } else {
                0.0
            };
            println!(
                "fixture=directed_ring synapses={} neurons={} density_percent={} total_spike_events={} fixture_sha256={} topology_sha256={} final_topology_sha256={} final_state_sha256={} p50_step_ms={:.6} p95_step_ms={:.6} measured_duration_seconds={:.6} spike_events_per_second={:.0} measured_spike_events={} final_trace_entries={} peak_working_set_bytes={}",
                synapses,
                synapses,
                density,
                fixture.spike_event_count,
                fixture.fixture_sha256,
                fixture.topology_sha256,
                first.final_topology_sha256,
                first.final_state_sha256,
                first.p50_ms,
                first.p95_ms,
                first.measured_duration_seconds,
                event_throughput,
                first.measured_events,
                first.final_trace_count,
                peak_working_set_bytes()
                    .map_or_else(|| "unavailable".to_owned(), |bytes| bytes.to_string())
            );
        }
    }
    println!("note=informational_only_no_performance_threshold");
    Ok(())
}

fn build_fixture(synapse_count: usize, density: usize) -> Result<Fixture, Box<dyn Error>> {
    let mut graph = SparseGraph::new();
    let mut neurons = Vec::with_capacity(synapse_count);
    for _ in 0..synapse_count {
        neurons.push(graph.add_neuron()?);
    }

    let mut fixture_hash = Sha256::new();
    let mut topology_hash = Sha256::new();
    fixture_hash.update(b"NC-STDP-BENCH-v1\n");
    fixture_hash.update(
        format!(
            "seed={SEED};synapses={synapse_count};steps={TOTAL_STEPS};density_percent={density}\n"
        )
        .as_bytes(),
    );

    for slot in 0..synapse_count {
        let target = (slot + 1) % synapse_count;
        let id = graph.add_synapse(
            neurons[slot],
            neurons[target],
            SynapsePolarity::Excitatory,
            1.0,
            1,
        )?;
        let line = format!(
            "S,{},{},{},{},{},{:.16},EXCITATORY,1\n",
            id.slot(),
            id.generation(),
            neurons[slot].slot(),
            neurons[slot].generation(),
            neurons[target].slot(),
            1.0
        );
        fixture_hash.update(line.as_bytes());
        topology_hash.update(
            format!(
                "T,{},{},{},{},{},{},{:?},{}\n",
                id.slot(),
                id.generation(),
                neurons[slot].slot(),
                neurons[slot].generation(),
                neurons[target].slot(),
                neurons[target].generation(),
                SynapsePolarity::Excitatory,
                1
            )
            .as_bytes(),
        );
    }

    let mut spike_event_count = 0;
    for step in 1..=TOTAL_STEPS {
        for (slot, neuron) in neurons.iter().enumerate() {
            if selects_spike(SEED, step, slot as u32, density) {
                spike_event_count += 1;
                fixture_hash.update(
                    format!("P,{step},{},{}\n", neuron.slot(), neuron.generation()).as_bytes(),
                );
            }
        }
    }

    Ok(Fixture {
        graph,
        neurons,
        density_percent: density,
        fixture_sha256: hex_digest(&fixture_hash.finalize()),
        topology_sha256: hex_digest(&topology_hash.finalize()),
        spike_event_count,
    })
}

fn run_fixture(synapses: usize, density: usize) -> Result<RunResult, Box<dyn Error>> {
    let mut fixture = build_fixture(synapses, density)?;
    let mut engine = StdpEngine::new(StdpConfig {
        a_plus_na: 0.1,
        a_minus_na: 0.12,
        tau_pre_steps: 20.0,
        tau_post_steps: 25.0,
        w_min_na: 0.0,
        w_max_na: 2.0,
    })?;

    fixture.graph.drain_due(SimStep::new(1))?;
    let mut latencies = Vec::with_capacity(MEASURED_STEPS as usize);
    let mut measured_events = 0;
    for step in 1..=TOTAL_STEPS {
        let spikes: Vec<_> = fixture
            .neurons
            .iter()
            .enumerate()
            .filter_map(|(slot, neuron)| {
                selects_spike(SEED, step, slot as u32, fixture.density_percent).then_some(*neuron)
            })
            .collect();
        let started = Instant::now();
        for source in &spikes {
            fixture.graph.schedule_spike(*source, SimStep::new(step))?;
        }
        let report = engine.process_step(&mut fixture.graph, SimStep::new(step), &spikes)?;
        fixture.graph.drain_due(SimStep::new(step + 1))?;
        let elapsed_ms = started.elapsed().as_secs_f64() * 1_000.0;
        if step > WARMUP_STEPS {
            latencies.push(elapsed_ms);
            measured_events += spikes.len();
        }
        if report.weight_updates.iter().any(|update| {
            !update.new_weight_na.is_finite() || !(0.0..=2.0).contains(&update.new_weight_na)
        }) {
            return Err(std::io::Error::other("invalid STDP update in benchmark").into());
        }
    }

    let final_topology_sha256 = topology_digest(&fixture.graph, &fixture.neurons)?;
    if final_topology_sha256 != fixture.topology_sha256 {
        return Err(std::io::Error::other("STDP changed fixed graph topology").into());
    }
    let snapshot = engine.snapshot();
    if snapshot.traces.iter().any(|trace| {
        !trace.pre_trace.is_finite()
            || !trace.post_trace.is_finite()
            || trace.pre_trace < 0.0
            || trace.post_trace < 0.0
    }) {
        return Err(std::io::Error::other("STDP trace invariant failed").into());
    }
    let final_state_sha256 = state_digest(
        &fixture.graph,
        &fixture.neurons,
        &snapshot.traces,
        snapshot.traces_initialized,
    )?;
    Ok(RunResult {
        p50_ms: percentile(&mut latencies.clone(), 0.50),
        p95_ms: percentile(&mut latencies, 0.95),
        measured_events,
        measured_duration_seconds: latencies.iter().sum::<f64>() / 1_000.0,
        final_state_sha256,
        final_trace_count: snapshot.traces.len(),
        final_topology_sha256,
    })
}

fn selects_spike(seed: u64, step: u64, neuron_slot: u32, density: usize) -> bool {
    let mut value = seed ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ u64::from(neuron_slot);
    value ^= value >> 12;
    value ^= value << 25;
    value ^= value >> 27;
    value = value.wrapping_mul(0x2545_F491_4F6C_DD1D);
    value % 100 < density as u64
}

fn topology_digest(
    graph: &SparseGraph,
    neurons: &[neuralcore::NeuronId],
) -> Result<String, Box<dyn Error>> {
    let mut hash = Sha256::new();
    for neuron in neurons {
        for synapse in graph.outgoing_synapses(*neuron)? {
            hash.update(
                format!(
                    "T,{},{},{},{},{},{},{:?},{}\n",
                    synapse.id.slot(),
                    synapse.id.generation(),
                    synapse.source.slot(),
                    synapse.source.generation(),
                    synapse.target.slot(),
                    synapse.target.generation(),
                    synapse.polarity,
                    synapse.delay_steps
                )
                .as_bytes(),
            );
        }
    }
    Ok(hex_digest(&hash.finalize()))
}

fn state_digest(
    graph: &SparseGraph,
    neurons: &[neuralcore::NeuronId],
    traces: &[neuralcore::StdpTraceSnapshot],
    traces_initialized: bool,
) -> Result<String, Box<dyn Error>> {
    let mut hash = Sha256::new();
    hash.update([u8::from(traces_initialized)]);
    for neuron in neurons {
        for synapse in graph.outgoing_synapses(*neuron)? {
            hash.update(synapse.id.slot().to_le_bytes());
            hash.update(synapse.id.generation().to_le_bytes());
            hash.update(synapse.weight_na.to_bits().to_le_bytes());
        }
    }
    for trace in traces {
        hash.update(trace.synapse_id.slot().to_le_bytes());
        hash.update(trace.synapse_id.generation().to_le_bytes());
        hash.update(trace.pre_trace.to_bits().to_le_bytes());
        hash.update(trace.post_trace.to_bits().to_le_bytes());
        hash.update(trace.last_trace_step.value().to_le_bytes());
    }
    Ok(hex_digest(&hash.finalize()))
}

fn expected_fixture_hash(synapses: usize, density: usize) -> &'static str {
    match (synapses, density) {
        (1_000, 1) => "c2be6bc19d5ff24dffcf19f6935c51a9d1599dabbabd734c4c303ab88d3c4e47",
        (1_000, 10) => "fedb53dad385e268cb410fe2e0ea95e20635477c2b709594db79f12f35cefb22",
        (1_000, 50) => "a938c99d18c0eb1998bddc98d698b11e0fd2b9591b5840a26164b437d14ef256",
        (10_000, 1) => "c069be5f635e32343ae7409a067b67b0983975018d02816c4422800604adb24c",
        (10_000, 10) => "4f1ea3527de03ff5b1bf68e1449240f1b6d727bfbab78599666130c5bb3f40a4",
        (10_000, 50) => "07dc96a00f1e95a2603b0cc99df0a244ec8d5e9b0d3c0fd868008d2c323b2cc6",
        (100_000, 1) => "e9babd783d0e07bb873759a4aec35a62d555124415672b78df9b9688ccf35550",
        (100_000, 10) => "d3385078646e00584f75dc1a109c62d5fe25de12b89ec2089d184cc648a740de",
        (100_000, 50) => "1a2ad76d771920816e63cfbd5f683585bbe2f3c74474f6721c34fcca59683db9",
        _ => "unknown",
    }
}

fn expected_event_count(synapses: usize, density: usize) -> usize {
    match (synapses, density) {
        (1_000, 1) => 1_069,
        (1_000, 10) => 10_449,
        (1_000, 50) => 52_467,
        (10_000, 1) => 10_463,
        (10_000, 10) => 104_814,
        (10_000, 50) => 524_917,
        (100_000, 1) => 104_930,
        (100_000, 10) => 1_049_423,
        (100_000, 50) => 5_249_772,
        _ => 0,
    }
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
fn total_ram_bytes() -> Option<u64> {
    std::fs::read_to_string("/proc/meminfo")
        .ok()?
        .lines()
        .find_map(|line| {
            let rest = line.strip_prefix("MemTotal:")?;
            rest.split_whitespace()
                .next()?
                .parse::<u64>()
                .ok()?
                .checked_mul(1024)
        })
}

#[cfg(windows)]
fn total_ram_bytes() -> Option<u64> {
    let output = Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
        ])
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
fn total_ram_bytes() -> Option<u64> {
    None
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
