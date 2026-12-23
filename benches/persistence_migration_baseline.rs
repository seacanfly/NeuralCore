//! Informational M05-003 schema-migration codec benchmark.
//!
//! Each deterministic 1k/10k ring fixture runs five warm-up and one hundred
//! measured v1-to-v2 codec migrations. This isolates the pure transformation;
//! durable file/flush cost remains measured by persistence_store_baseline.

use std::collections::BTreeMap;
use std::error::Error;
#[cfg(target_os = "linux")]
use std::fs;
use std::process::Command;
use std::time::Instant;

use neuralcore::{
    CoreConfig, LifNeuron, LifParameters, SimStep, SnapshotCodec, SnapshotLimits, SparseGraph,
    SynapsePolarity,
};

const WARM_UPS: usize = 5;
const MEASURED_CYCLES: usize = 100;
const FIXTURE_GENERATION: u64 = 42;

fn main() -> Result<(), Box<dyn Error>> {
    let rustc_version =
        std::env::var("NEURALCORE_RUSTC_VERSION").unwrap_or_else(|_| command_version("rustc"));
    let cargo_version =
        std::env::var("NEURALCORE_CARGO_VERSION").unwrap_or_else(|_| command_version("cargo"));
    println!(
        "environment os={} arch={} cpu_model={} rustc_version={} cargo_version={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu_model(),
        rustc_version,
        cargo_version
    );

    for neuron_count in [1_000usize, 10_000usize] {
        let config = CoreConfig::new(format!("schema-migration-bench-{neuron_count}"))?;
        let (graph, models) = build_ring_fixture(neuron_count)?;
        let limits = SnapshotLimits::default();
        let source_bytes = SnapshotCodec::encode(&config, &graph, &models, FIXTURE_GENERATION)?;
        let expected_target =
            SnapshotCodec::encode_current(&config, &graph, &models, FIXTURE_GENERATION)?;
        let expected_migrations = vec![
            "m05-003-v1-to-v2".to_owned(),
            "m06-003-v2-to-v3".to_owned(),
        ];
        let mut migration_times = Vec::with_capacity(MEASURED_CYCLES);

        for cycle in 0..(WARM_UPS + MEASURED_CYCLES) {
            let started = Instant::now();
            let migrated = SnapshotCodec::migrate_to_current(&source_bytes, limits)?;
            let elapsed_us = started.elapsed().as_micros();

            assert_eq!(
                migrated.bytes, expected_target,
                "migration output differs from the canonical current-schema encoding"
            );
            assert_eq!(migrated.report.source_schema, 1);
            assert_eq!(migrated.report.target_schema, 3);
            assert_eq!(migrated.report.applied_migrations, expected_migrations);

            if cycle >= WARM_UPS {
                migration_times.push(elapsed_us);
            }
        }

        migration_times.sort_unstable();
        println!(
            "summary benchmark=codec_v1_to_v3 neurons={} synapses={} pending_events={} lif_models={} generation={} warmups={} measured_cycles={} source_bytes={} target_bytes={} migration_median_us={} migration_p95_us={} peak_working_set_bytes={}",
            neuron_count,
            graph.stats().synapse_count,
            graph.stats().pending_event_count,
            models.len(),
            FIXTURE_GENERATION,
            WARM_UPS,
            MEASURED_CYCLES,
            source_bytes.len(),
            expected_target.len(),
            percentile_nearest_rank(&migration_times, 0.50),
            percentile_nearest_rank(&migration_times, 0.95),
            peak_working_set_bytes().map_or_else(|| "unavailable".to_owned(), |v| v.to_string())
        );
    }

    println!(
        "note=informational_only_no_latency_threshold;scope=pure_codec_migration;durable_commit_cost_is_measured_by_persistence_store_baseline"
    );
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
