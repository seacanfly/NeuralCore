//! Deterministic MB-001..009 composition benchmark matrix.
//!
//! Full runs use the frozen 5+30 (MB-001..008) and 3+10 (MB-009)
//! iteration protocol. Pass --smoke to exercise MB-006 with one warm-up
//! and one measured iteration in CI.

use std::error::Error;
use std::process::Command;
use std::time::{Duration, Instant};

use neuralcore::{
    HebbianConfig, HebbianEngine, HomeostasisConfig, HomeostasisEngine, LearningEventLog,
    LearningRule, PlasticityCoordinator, PlasticityMode, SimStep, SparseGraph, StdpConfig,
    StdpEngine, SynapseId, SynapsePolarity,
};
use sha2::{Digest, Sha256};

#[derive(Clone, Copy)]
struct Spec {
    id: &'static str,
    neurons: usize,
    synapses: usize,
    activity_numerator: usize,
    activity_denominator: usize,
    steps: usize,
    overlapping_sequence: bool,
    population_prefix: bool,
    log_capacity: usize,
    warmups: usize,
    measured: usize,
}

const SPECS: [Spec; 9] = [
    Spec {
        id: "MB-001",
        neurons: 128,
        synapses: 512,
        activity_numerator: 1,
        activity_denominator: 100,
        steps: 100,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 4096,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-002",
        neurons: 1_024,
        synapses: 8_192,
        activity_numerator: 5,
        activity_denominator: 100,
        steps: 100,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 4096,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-003",
        neurons: 4_096,
        synapses: 65_536,
        activity_numerator: 20,
        activity_denominator: 100,
        steps: 100,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 4096,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-004",
        neurons: 4_096,
        synapses: 65_536,
        activity_numerator: 50,
        activity_denominator: 100,
        steps: 100,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 4096,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-005",
        neurons: 4_096,
        synapses: 65_536,
        activity_numerator: 80,
        activity_denominator: 100,
        steps: 100,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 4096,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-006",
        neurons: 512,
        synapses: 4_096,
        activity_numerator: 0,
        activity_denominator: 1,
        steps: 10,
        overlapping_sequence: true,
        population_prefix: true,
        log_capacity: 4096,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-007",
        neurons: 1_024,
        synapses: 8_192,
        activity_numerator: 5,
        activity_denominator: 100,
        steps: 20,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 4096,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-008",
        neurons: 512,
        synapses: 4_096,
        activity_numerator: 100,
        activity_denominator: 100,
        steps: 20,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 32,
        warmups: 5,
        measured: 30,
    },
    Spec {
        id: "MB-009",
        neurons: 10_000,
        synapses: 100_000,
        activity_numerator: 5,
        activity_denominator: 100,
        steps: 100,
        overlapping_sequence: false,
        population_prefix: false,
        log_capacity: 4096,
        warmups: 3,
        measured: 10,
    },
];

struct Fixture {
    graph: SparseGraph,
    neurons: Vec<neuralcore::NeuronId>,
    edge_ids: Vec<SynapseId>,
    spikes_by_step: Vec<Vec<neuralcore::NeuronId>>,
    topology_sha256: String,
    fixture_sha256: String,
    population_incoming_edges: usize,
}

#[derive(Default)]
struct Sample {
    step_durations: Vec<Duration>,
    processed_steps: usize,
    spike_count: usize,
    changed_weights: usize,
    generated_events: usize,
    stdp_invocations: usize,
    hebbian_invocations: usize,
    hebbian_incoming_visits: usize,
    weight_candidate_visits: usize,
    homeostasis_invocations: usize,
    homeostasis_windows: usize,
    topology_sha256: String,
    fixture_sha256: String,
    homeostasis_incoming_edges: usize,
    final_weights_sha256: String,
    event_log_sha256: String,
    final_state_sha256: String,
    retained_events: usize,
    dropped_events: u64,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args = std::env::args().collect::<Vec<_>>();
    if let Some(index) = args.iter().position(|arg| arg == "--fixture") {
        let fixture_id = args
            .get(index + 1)
            .ok_or_else(|| std::io::Error::other("--fixture requires an MB identifier"))?;
        let spec = SPECS
            .iter()
            .find(|spec| spec.id == fixture_id)
            .copied()
            .ok_or_else(|| std::io::Error::other("unknown MB fixture identifier"))?;
        return run_spec(spec, args.iter().any(|arg| arg == "--smoke-child"));
    }

    let smoke = args.iter().any(|arg| arg == "--smoke");
    println!("benchmark=plasticity_composition_baseline process_isolation=per_fixture");
    let executable = std::env::current_exe()?;
    for spec in SPECS {
        if smoke && spec.id != "MB-006" {
            continue;
        }
        let mut child = Command::new(&executable);
        child.arg("--fixture").arg(spec.id);
        if smoke {
            child.arg("--smoke-child");
        }
        let output = child.output()?;
        print!("{}", String::from_utf8_lossy(&output.stdout));
        if !output.status.success() {
            eprint!("{}", String::from_utf8_lossy(&output.stderr));
            return Err(
                std::io::Error::other(format!("{} benchmark subprocess failed", spec.id)).into(),
            );
        }
    }
    println!("note=informational_only_no_absolute_throughput_threshold");
    Ok(())
}

fn run_spec(spec: Spec, smoke: bool) -> Result<(), Box<dyn Error>> {
    println!(
        "benchmark=plasticity_composition_baseline fixture_process={}",
        spec.id
    );
    println!(
        "os={} arch={} cpu_model={} total_ram_bytes={} rustc={} cargo={} commit={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        cpu_model(),
        total_ram_bytes().map_or_else(|| "unavailable".to_owned(), |v| v.to_string()),
        command_version("rustc"),
        command_version("cargo"),
        command_output("git", &["rev-parse", "HEAD"]).unwrap_or_else(|| "unavailable".to_owned())
    );

    let warmups = if smoke { 1 } else { spec.warmups };
    let measured = if smoke { 1 } else { spec.measured };
    let mut samples = Vec::with_capacity(measured);
    for iteration in 0..(warmups + measured) {
        let sample = run_iteration(spec)?;
        if iteration >= warmups {
            samples.push(sample);
        }
    }
    emit_summary(spec, &samples)?;
    Ok(())
}

fn run_iteration(spec: Spec) -> Result<Sample, Box<dyn Error>> {
    let mut fixture = build_fixture(spec)?;
    let population = if spec.population_prefix {
        vec![fixture.neurons[0], fixture.neurons[1]]
    } else {
        fixture.neurons.clone()
    };
    let homeostasis = HomeostasisEngine::new(
        HomeostasisConfig {
            target_rate_per_step: 0.2,
            gain: 0.5,
            factor_min: 0.5,
            factor_max: 1.5,
            weight_min_na: 0.0,
            weight_max_na: 2.0,
        },
        population,
        &fixture.graph,
    )?;
    let mut coordinator = PlasticityCoordinator::new(
        PlasticityMode::Combined,
        &fixture.graph,
        Some(StdpEngine::new(StdpConfig {
            a_plus_na: 0.1,
            a_minus_na: 0.1,
            tau_pre_steps: if spec.overlapping_sequence { 1.0 } else { 20.0 },
            tau_post_steps: if spec.overlapping_sequence { 1.0 } else { 25.0 },
            w_min_na: 0.0,
            w_max_na: 2.0,
        })?),
        Some(HebbianEngine::new(HebbianConfig {
            eta: 0.1,
            w_max_na: 2.0,
        })?),
        Some(homeostasis),
        LearningEventLog::new(spec.log_capacity)?,
    )?;

    let mut sample = Sample {
        topology_sha256: fixture.topology_sha256.clone(),
        fixture_sha256: fixture.fixture_sha256.clone(),
        homeostasis_incoming_edges: fixture.population_incoming_edges,
        ..Sample::default()
    };
    let mut all_step_durations = Vec::with_capacity(spec.steps);
    for (index, spikes) in fixture.spikes_by_step.iter().enumerate() {
        let step = SimStep::new(index as u64);
        let hebbian_incoming_visits = spikes.iter().try_fold(0usize, |total, neuron| {
            Ok::<usize, Box<dyn Error>>(total + fixture.graph.incoming_synapses(*neuron)?.len())
        })?;
        let started = Instant::now();
        let report = coordinator.process_step(&mut fixture.graph, step, spikes)?;
        let elapsed = started.elapsed();
        let next_step = step
            .checked_add(1)
            .ok_or_else(|| std::io::Error::other("simulation step overflow"))?;
        fixture.graph.drain_due(next_step)?;
        all_step_durations.push(elapsed);
        sample.processed_steps += 1;
        sample.spike_count += spikes.len();
        sample.changed_weights += report.committed_weight_updates;
        sample.generated_events += report.appended_events.len();
        sample.hebbian_incoming_visits += hebbian_incoming_visits;
        sample.weight_candidate_visits += report
            .stdp
            .as_ref()
            .map_or(0, |rule| rule.weight_updates.len());
        sample.weight_candidate_visits += report
            .hebbian
            .as_ref()
            .map_or(0, |rule| rule.weight_updates.len());
        sample.weight_candidate_visits += report
            .homeostasis
            .as_ref()
            .map_or(0, |rule| rule.weight_updates.len());
        sample.stdp_invocations += if report.stdp.is_some() { 1 } else { 0 };
        sample.hebbian_invocations += if report.hebbian.is_some() { 1 } else { 0 };
        if let Some(homeostasis) = report.homeostasis {
            sample.homeostasis_invocations += 1;
            if homeostasis.window_completed {
                sample.homeostasis_windows += 1;
            }
        }
    }
    sample.step_durations = all_step_durations;
    let final_topology_sha256 = topology_digest(&fixture.graph, &fixture.edge_ids)?;
    if final_topology_sha256 != fixture.topology_sha256 {
        return Err(std::io::Error::other("plasticity changed graph topology").into());
    }
    sample.final_weights_sha256 = weights_digest(&fixture.graph, &fixture.edge_ids)?;
    let event_snapshot = coordinator.event_log().snapshot();
    let event_bytes = serde_json::to_vec(&event_snapshot)?;
    sample.event_log_sha256 = hex_digest(&event_bytes);
    sample.retained_events = event_snapshot.events.len();
    sample.dropped_events = event_snapshot.dropped_count;
    if spec.overlapping_sequence {
        let edge = fixture.edge_ids[0];
        let event = event_snapshot
            .events
            .iter()
            .find(|event| {
                event.rule == LearningRule::Homeostasis
                    && event.synapse_id == edge
                    && event.step == SimStep::new(9)
            })
            .ok_or_else(|| {
                std::io::Error::other("MB-006 missing the expected step-9 homeostasis event")
            })?;
        if (event.new_weight_na - event.old_weight_na * 0.95).abs() > 1.0e-12 {
            return Err(
                std::io::Error::other("MB-006 homeostasis factor differs from 0.95").into(),
            );
        }
    }
    if spec.id == "MB-008" && (sample.retained_events > 32 || sample.dropped_events == 0) {
        return Err(
            std::io::Error::other("MB-008 did not demonstrate bounded FIFO overflow").into(),
        );
    }
    let mut final_state = Sha256::new();
    final_state.update(sample.final_weights_sha256.as_bytes());
    final_state.update(sample.event_log_sha256.as_bytes());
    final_state.update(serde_json::to_vec(&coordinator.snapshot())?);
    sample.final_state_sha256 = format!("{:x}", final_state.finalize());
    Ok(sample)
}

fn build_fixture(spec: Spec) -> Result<Fixture, Box<dyn Error>> {
    let mut graph = SparseGraph::new();
    let mut neurons = Vec::with_capacity(spec.neurons);
    for _ in 0..spec.neurons {
        neurons.push(graph.add_neuron()?);
    }
    let mut edge_ids = Vec::with_capacity(spec.synapses);
    'edges: for source in 0..spec.neurons {
        for target in 0..spec.neurons {
            if source == target {
                continue;
            }
            let polarity = if (source * 31 + target) % 7 == 0 {
                SynapsePolarity::Inhibitory
            } else {
                SynapsePolarity::Excitatory
            };
            edge_ids.push(graph.add_synapse(neurons[source], neurons[target], polarity, 1.0, 1)?);
            if edge_ids.len() == spec.synapses {
                break 'edges;
            }
        }
    }
    if edge_ids.len() != spec.synapses {
        return Err(std::io::Error::other("requested graph exceeds directed edge capacity").into());
    }

    let spikes_by_step = if spec.overlapping_sequence {
        let sequence = [
            vec![neurons[0]],
            vec![neurons[1]],
            vec![neurons[0], neurons[1]],
            vec![],
            vec![neurons[1]],
            vec![],
            vec![],
            vec![],
            vec![],
            vec![],
        ];
        sequence.to_vec()
    } else {
        (0..spec.steps)
            .map(|step| {
                let count =
                    (spec.neurons * spec.activity_numerator).div_ceil(spec.activity_denominator);
                let mut indices = (0..count)
                    .map(|j| (step * 131 + j * 997) % spec.neurons)
                    .collect::<Vec<_>>();
                indices.sort_unstable();
                indices.dedup();
                indices.into_iter().map(|index| neurons[index]).collect()
            })
            .collect()
    };

    let topology_sha256 = topology_digest(&graph, &edge_ids)?;
    let mut fixture_hash = Sha256::new();
    fixture_hash.update(spec.id.as_bytes());
    fixture_hash.update((spec.neurons as u64).to_le_bytes());
    fixture_hash.update((spec.synapses as u64).to_le_bytes());
    fixture_hash.update(topology_sha256.as_bytes());
    for spikes in &spikes_by_step {
        fixture_hash.update((spikes.len() as u64).to_le_bytes());
        for id in spikes {
            fixture_hash.update(id.slot().to_le_bytes());
            fixture_hash.update(id.generation().to_le_bytes());
        }
    }
    let population_incoming_edges = if spec.population_prefix {
        graph.incoming_synapses(neurons[0])?.len() + graph.incoming_synapses(neurons[1])?.len()
    } else {
        edge_ids.len()
    };
    Ok(Fixture {
        graph,
        neurons,
        edge_ids,
        spikes_by_step,
        topology_sha256,
        fixture_sha256: format!("{:x}", fixture_hash.finalize()),
        population_incoming_edges,
    })
}

fn emit_summary(spec: Spec, samples: &[Sample]) -> Result<(), Box<dyn Error>> {
    let first = samples
        .first()
        .ok_or_else(|| std::io::Error::other("no measured samples"))?;
    for sample in samples.iter().skip(1) {
        if sample.topology_sha256 != first.topology_sha256
            || sample.fixture_sha256 != first.fixture_sha256
            || sample.final_weights_sha256 != first.final_weights_sha256
            || sample.event_log_sha256 != first.event_log_sha256
            || sample.final_state_sha256 != first.final_state_sha256
            || sample.processed_steps != first.processed_steps
            || sample.spike_count != first.spike_count
            || sample.generated_events != first.generated_events
            || sample.changed_weights != first.changed_weights
            || sample.stdp_invocations != first.stdp_invocations
            || sample.hebbian_invocations != first.hebbian_invocations
            || sample.hebbian_incoming_visits != first.hebbian_incoming_visits
            || sample.weight_candidate_visits != first.weight_candidate_visits
            || sample.homeostasis_invocations != first.homeostasis_invocations
            || sample.homeostasis_windows != first.homeostasis_windows
            || sample.retained_events != first.retained_events
            || sample.dropped_events != first.dropped_events
        {
            return Err(
                std::io::Error::other(format!("{} replay digest/count mismatch", spec.id)).into(),
            );
        }
    }
    let mut times = samples
        .iter()
        .flat_map(|s| s.step_durations.iter().copied())
        .collect::<Vec<_>>();
    times.sort_unstable();
    let total_seconds = samples
        .iter()
        .flat_map(|s| s.step_durations.iter())
        .map(Duration::as_secs_f64)
        .sum::<f64>();
    let steps = samples.iter().map(|s| s.processed_steps).sum::<usize>();
    let spikes = samples.iter().map(|s| s.spike_count).sum::<usize>();
    let changed = samples.iter().map(|s| s.changed_weights).sum::<usize>();
    let events = samples.iter().map(|s| s.generated_events).sum::<usize>();
    let stdp_invocations = samples.iter().map(|s| s.stdp_invocations).sum::<usize>();
    let hebbian_invocations = samples.iter().map(|s| s.hebbian_invocations).sum::<usize>();
    let hebbian_incoming_visits = samples
        .iter()
        .map(|s| s.hebbian_incoming_visits)
        .sum::<usize>();
    let weight_candidate_visits = samples
        .iter()
        .map(|s| s.weight_candidate_visits)
        .sum::<usize>();
    let homeostasis_invocations = samples
        .iter()
        .map(|s| s.homeostasis_invocations)
        .sum::<usize>();
    let windows = samples.iter().map(|s| s.homeostasis_windows).sum::<usize>();
    let traversed_synapses = 2 * spec.synapses * steps
        + hebbian_incoming_visits
        + first.homeostasis_incoming_edges * windows
        + weight_candidate_visits
        + changed;
    println!(
        "fixture={} neurons={} synapses={} steps={} iterations={} spikes={} changed_weights={} event_records={} stdp_invocations={} hebbian_invocations={} homeostasis_invocations={} log_capacity={} rule_weight_candidates={} hebbian_incoming_visits={} synapse_visits={} retained_events_per_iteration={} dropped_events_per_iteration={} homeostasis_windows={} p50_step_us={:.3} p95_step_us={:.3} processed_steps_per_second={:.0} traversed_synapses_per_second={:.0} changed_weights_per_second={:.0} event_records_per_second={:.0} topology_sha256={} fixture_sha256={} final_weights_sha256={} event_log_sha256={} final_state_sha256={} peak_rss_bytes={}",
        spec.id,
        spec.neurons,
        spec.synapses,
        steps,
        samples.len(),
        spikes,
        changed,
        events,
        stdp_invocations,
        hebbian_invocations,
        homeostasis_invocations,
        spec.log_capacity,
        weight_candidate_visits,
        hebbian_incoming_visits,
        traversed_synapses,
        first.retained_events,
        first.dropped_events,
        windows,
        percentile_us(&times, 0.50),
        percentile_us(&times, 0.95),
        rate(steps as f64, total_seconds),
        rate(traversed_synapses as f64, total_seconds),
        rate(changed as f64, total_seconds),
        rate(events as f64, total_seconds),
        first.topology_sha256,
        first.fixture_sha256,
        first.final_weights_sha256,
        first.event_log_sha256,
        first.final_state_sha256,
        peak_rss_bytes().map_or_else(|| "unavailable".to_owned(), |v| v.to_string())
    );
    Ok(())
}

fn topology_digest(graph: &SparseGraph, edge_ids: &[SynapseId]) -> Result<String, Box<dyn Error>> {
    let mut topology = Sha256::new();
    for id in edge_ids {
        let synapse = graph.synapse(*id)?;
        topology.update(id.slot().to_le_bytes());
        topology.update(id.generation().to_le_bytes());
        topology.update(synapse.source.slot().to_le_bytes());
        topology.update(synapse.source.generation().to_le_bytes());
        topology.update(synapse.target.slot().to_le_bytes());
        topology.update(synapse.target.generation().to_le_bytes());
        topology.update([match synapse.polarity {
            SynapsePolarity::Excitatory => 0,
            SynapsePolarity::Inhibitory => 1,
        }]);
        topology.update(synapse.delay_steps.to_le_bytes());
    }
    Ok(format!("{:x}", topology.finalize()))
}

fn weights_digest(graph: &SparseGraph, edge_ids: &[SynapseId]) -> Result<String, Box<dyn Error>> {
    let mut digest = Sha256::new();
    for id in edge_ids {
        let synapse = graph.synapse(*id)?;
        digest.update(id.slot().to_le_bytes());
        digest.update(id.generation().to_le_bytes());
        digest.update(synapse.weight_na.to_bits().to_le_bytes());
    }
    Ok(format!("{:x}", digest.finalize()))
}

fn hex_digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn percentile_us(values: &[Duration], percentile: f64) -> f64 {
    if values.is_empty() {
        return 0.0;
    }
    let index = ((values.len() as f64 * percentile).ceil() as usize)
        .saturating_sub(1)
        .min(values.len() - 1);
    values[index].as_secs_f64() * 1_000_000.0
}

fn rate(value: f64, seconds: f64) -> f64 {
    if seconds > 0.0 { value / seconds } else { 0.0 }
}

fn command_output(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new(program).args(args).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

fn command_version(program: &str) -> String {
    command_output(program, &["--version"]).unwrap_or_else(|| "unavailable".to_owned())
}

fn cpu_model() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(contents) = std::fs::read_to_string("/proc/cpuinfo")
            && let Some(value) = contents
                .lines()
                .find_map(|line| line.strip_prefix("model name\t: "))
        {
            return value.to_owned();
        }
    }
    #[cfg(windows)]
    {
        if let Some(value) = command_output(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)",
            ],
        ) {
            return value;
        }
    }
    "unavailable".to_owned()
}

fn total_ram_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let contents = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kib = contents.lines().find_map(|line| {
            line.strip_prefix("MemTotal:")?
                .split_whitespace()
                .next()?
                .parse::<u64>()
                .ok()
        })?;
        return Some(kib * 1024);
    }
    #[cfg(windows)]
    {
        return command_output(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
            ],
        )?
        .parse()
        .ok();
    }
    #[allow(unreachable_code)]
    None
}

fn peak_rss_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let contents = std::fs::read_to_string("/proc/self/status").ok()?;
        let kib = contents.lines().find_map(|line| {
            line.strip_prefix("VmHWM:")?
                .split_whitespace()
                .next()?
                .parse::<u64>()
                .ok()
        })?;
        return Some(kib * 1024);
    }
    #[cfg(windows)]
    {
        let pid = std::process::id().to_string();
        return command_output(
            "powershell",
            &[
                "-NoProfile",
                "-Command",
                &format!("(Get-Process -Id {pid}).PeakWorkingSet64"),
            ],
        )?
        .parse()
        .ok();
    }
    #[allow(unreachable_code)]
    None
}
