//! Informational M05-002 durable-store benchmark.
//!
//! Each size runs five warm-up and one hundred measured save/load cycles.
//! No latency threshold is defined; results establish a descriptive baseline.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use neuralcore::{
    CoreConfig, LifNeuron, LifParameters, SimStep, SnapshotLimits, SnapshotStore, SparseGraph,
    SynapsePolarity,
};

const WARM_UPS: usize = 5;
const MEASURED_CYCLES: usize = 100;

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
        let config = CoreConfig::new(format!("durable-store-bench-{neuron_count}"))?;
        let (graph, models) = build_ring_fixture(neuron_count)?;
        let directory = tempfile::tempdir()?;
        let store = SnapshotStore::open(directory.path(), SnapshotLimits::default())?;
        let mut save_times = Vec::with_capacity(MEASURED_CYCLES);
        let mut load_times = Vec::with_capacity(MEASURED_CYCLES);
        let mut encoded_bytes = 0usize;
        let mut max_temp_file_bytes = 0usize;

        for cycle in 0..(WARM_UPS + MEASURED_CYCLES) {
            let save_started = Instant::now();
            let commit = store.save(&config, &graph, &models)?;
            let save_us = save_started.elapsed().as_micros();

            let load_started = Instant::now();
            let loaded = store.load()?.ok_or("saved snapshot unexpectedly missing")?;
            let load_us = load_started.elapsed().as_micros();
            assert_eq!(loaded.network.generation, commit.generation);
            assert_eq!(loaded.envelope_sha256, commit.envelope_sha256);
            assert_eq!(loaded.network.graph.stats(), graph.stats());

            encoded_bytes = fs::metadata(directory.path().join(match commit.slot {
                neuralcore::SnapshotSlot::A => "snapshot.a.ncs",
                neuralcore::SnapshotSlot::B => "snapshot.b.ncs",
            }))?
            .len() as usize;
            max_temp_file_bytes = max_temp_file_bytes.max(encoded_bytes);

            if cycle >= WARM_UPS {
                save_times.push(save_us);
                load_times.push(load_us);
            }
        }

        let (mount, filesystem) = filesystem_info(directory.path());
        save_times.sort_unstable();
        load_times.sort_unstable();
        println!(
            "summary neurons={} synapses={} pending_events={} lif_models={} warmups={} measured_cycles={} encoded_bytes={} configured_read_ceiling_bytes={} max_temp_file_bytes={} filesystem={} mount={} save_median_us={} save_p95_us={} load_median_us={} load_p95_us={} peak_working_set_bytes={}",
            neuron_count,
            graph.stats().synapse_count,
            graph.stats().pending_event_count,
            models.len(),
            WARM_UPS,
            MEASURED_CYCLES,
            encoded_bytes,
            SnapshotLimits::default().max_payload_bytes + 64,
            max_temp_file_bytes,
            filesystem,
            mount,
            percentile_nearest_rank(&save_times, 0.50),
            percentile_nearest_rank(&save_times, 0.95),
            percentile_nearest_rank(&load_times, 0.50),
            percentile_nearest_rank(&load_times, 0.95),
            peak_working_set_bytes().map_or_else(|| "unavailable".to_owned(), |v| v.to_string())
        );
    }

    println!("note=informational_only_no_latency_threshold");
    Ok(())
}

fn build_ring_fixture(
    neuron_count: usize,
) -> Result<(SparseGraph, BTreeMap<neuralcore::NeuronId, LifNeuron>), Box<dyn Error>> {
    let mut graph = SparseGraph::new();
    let mut ids = Vec::with_capacity(neuron_count);
    for _ in 0..neuron_count {
        ids.push(graph.add_neuron()?);
    }
    for index in 0..neuron_count {
        graph.add_synapse(
            ids[index],
            ids[(index + 1) % neuron_count],
            SynapsePolarity::Excitatory,
            0.25,
            1,
        )?;
    }
    graph.schedule_spike(ids[0], SimStep::ZERO)?;
    let parameters = LifParameters {
        dt_ms: 1.0,
        tau_m_ms: 10.0,
        resting_potential_mv: -65.0,
        reset_potential_mv: -65.0,
        threshold_potential_mv: -50.0,
        membrane_resistance_mohm: 100.0,
        refractory_period_ms: 2.0,
    };
    let models = ids
        .into_iter()
        .map(|id| Ok((id, LifNeuron::new(parameters, -65.0, 0.0)?)))
        .collect::<Result<BTreeMap<_, _>, neuralcore::NeuronError>>()?;
    Ok((graph, models))
}

fn percentile_nearest_rank(sorted: &[u128], percentile: f64) -> u128 {
    let rank = ((percentile * sorted.len() as f64).ceil() as usize).max(1);
    sorted[rank - 1]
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
        .and_then(|text| {
            text.lines().find_map(|line| {
                let (key, value) = line.split_once(':')?;
                (key.trim() == "model name").then(|| value.trim().to_owned())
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
        .unwrap_or_else(|| "unavailable".to_owned())
}

#[cfg(not(any(target_os = "linux", windows)))]
fn cpu_model() -> String {
    "unavailable".to_owned()
}

#[cfg(target_os = "linux")]
fn filesystem_info(path: &Path) -> (String, String) {
    let canonical = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mounts = fs::read_to_string("/proc/mounts").unwrap_or_default();
    mounts
        .lines()
        .filter_map(|line| {
            let fields = line.split_whitespace().collect::<Vec<_>>();
            if fields.len() < 3 {
                return None;
            }
            let mount = fields[1].replace("\\040", " ");
            canonical
                .starts_with(&mount)
                .then(|| (mount.len(), mount, fields[2].to_owned()))
        })
        .max_by_key(|(length, _, _)| *length)
        .map(|(_, mount, filesystem)| (mount, filesystem))
        .unwrap_or_else(|| ("unavailable".to_owned(), "unavailable".to_owned()))
}

#[cfg(windows)]
fn filesystem_info(path: &Path) -> (String, String) {
    let root = path
        .components()
        .next()
        .map(|part| part.as_os_str().to_string_lossy().to_string())
        .unwrap_or_default();
    let drive = root.trim_end_matches(['\\', '/']).trim_end_matches(':');
    let script = format!(
        "(Get-Volume -DriveLetter '{drive}' | Select-Object -First 1 -ExpandProperty FileSystemType)"
    );
    let filesystem = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", &script])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "unavailable".to_owned());
    (root, filesystem)
}

#[cfg(not(any(target_os = "linux", windows)))]
fn filesystem_info(_path: &Path) -> (String, String) {
    ("unavailable".to_owned(), "unavailable".to_owned())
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
