//! Informational benchmark for in-memory versioned snapshot encoding and restore.
//!
//! Measures the M05-001 codec only; no filesystem I/O or atomic-store behavior
//! is included. Five repetitions are reported for 1k and 10k neuron fixtures.

use std::collections::BTreeMap;
use std::error::Error;
use std::process::Command;
use std::time::Instant;

#[cfg(target_os = "linux")]
use std::fs;

use neuralcore::{CoreConfig, LifNeuron, LifParameters, SimStep, SnapshotCodec, SparseGraph, SynapsePolarity};

const REPETITIONS: usize = 5;

struct Measurement {
    encoded_bytes: usize,
    encode_us: u128,
    decode_us: u128,
    peak_working_set_bytes: Option<u64>,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!(
        "environment os={} arch={} cpu_model={} rustc_version={} cargo_version={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu_model(),
        command_version("rustc"),
        command_version("cargo")
    );

    for neuron_count in [1_000usize, 10_000usize] {
        let config = CoreConfig::new(format!("snapshot-bench-{neuron_count}"))?;
        let (graph, models) = build_fixture(neuron_count)?;
        let mut encode_times = Vec::with_capacity(REPETITIONS);
        let mut decode_times = Vec::with_capacity(REPETITIONS);
        let mut encoded_bytes = 0usize;

        for repetition in 1..=REPETITIONS {
            let encode_started = Instant::now();
            let encoded = SnapshotCodec::encode(&config, &graph, &models, 1)?;
            let encode_us = encode_started.elapsed().as_micros();

            let decode_started = Instant::now();
            let restored = SnapshotCodec::decode(&encoded)?;
            let decode_us = decode_started.elapsed().as_micros();

            assert_eq!(restored.graph.stats(), graph.stats());
            assert_eq!(restored.lif_neurons.len(), models.len());
            encode_times.push(encode_us);
            decode_times.push(decode_us);
            encoded_bytes = encoded.len();

            println!(
                "run neurons={} repetition={} encoded_bytes={} encode_us={} decode_us={}",
                neuron_count, repetition, encoded_bytes, encode_us, decode_us
            );
            std::hint::black_box(restored);
        }

        encode_times.sort_unstable();
        decode_times.sort_unstable();
        let peak = peak_working_set_bytes();
        println!(
            "summary neurons={} synapses={} pending_events={} lif_models={} encoded_bytes={} median_encode_us={} median_decode_us={} peak_working_set_bytes={}",
            neuron_count,
            graph.stats().synapse_count,
            graph.stats().pending_event_count,
            models.len(),
            encoded_bytes,
            encode_times[REPETITIONS / 2],
            decode_times[REPETITIONS / 2],
            peak.map_or_else(|| "unavailable".to_owned(), |value| value.to_string())
        );
    }

    println!("note=informational_only_no_performance_threshold");
    Ok(())
}

fn build_fixture(
    neuron_count: usize,
) -> Result<(SparseGraph, BTreeMap<neuralcore::NeuronId, LifNeuron>), Box<dyn Error>> {
    let mut graph = SparseGraph::new();
    let mut neuron_ids = Vec::with_capacity(neuron_count);
    for _ in 0..neuron_count {
        neuron_ids.push(graph.add_neuron()?);
    }

    for index in 0..neuron_count {
        graph.add_synapse(
            neuron_ids[index],
            neuron_ids[(index + 1) % neuron_count],
            SynapsePolarity::Excitatory,
            0.25,
            1,
        )?;
    }
    graph.schedule_spike(neuron_ids[0], SimStep::ZERO)?;

    let parameters = LifParameters {
        dt_ms: 1.0,
        tau_m_ms: 10.0,
        resting_potential_mv: -65.0,
        reset_potential_mv: -65.0,
        threshold_potential_mv: -50.0,
        membrane_resistance_mohm: 100.0,
        refractory_period_ms: 2.0,
    };
    let mut models = BTreeMap::new();
    for neuron_id in neuron_ids {
        models.insert(
            neuron_id,
            LifNeuron::new(parameters, -65.0, 0.0)?,
        );
    }
    Ok((graph, models))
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
    fs::read_to_string("/proc/cpuinfo")
        .ok()
        .and_then(|contents| {
            contents.lines().find_map(|line| {
                let (key, value) = line.split_once(':')?;
                matches!(key.trim(), "model name" | "Hardware")
                    .then(|| value.trim().to_owned())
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
    let status = fs::read_to_string("/proc/self/status").ok()?;
    let kb = status.lines().find_map(|line| {
        let value = line.strip_prefix("VmHWM:")?.split_whitespace().next()?;
        value.parse::<u64>().ok()
    })?;
    kb.checked_mul(1024)
}

#[cfg(windows)]
fn peak_working_set_bytes() -> Option<u64> {
    let script = format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id());
    let output = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout).trim().parse().ok()
}

#[cfg(not(any(target_os = "linux", windows)))]
fn peak_working_set_bytes() -> Option<u64> {
    None
}
