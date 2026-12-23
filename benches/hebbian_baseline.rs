//! Deterministic informational benchmark for the frozen M06-002 Hebbian fixtures.

use std::error::Error;
use std::time::Instant;

use neuralcore::{HebbianConfig, HebbianEngine, SimStep, SparseGraph, SynapsePolarity};
use sha2::{Digest, Sha256};

const SEED: u64 = 0x4845_4242;
const WARMUP_STEPS: u64 = 5;
const MEASURED_STEPS: u64 = 100;
const TOTAL_STEPS: u64 = WARMUP_STEPS + MEASURED_STEPS;
const ETA: f64 = 0.25;
const W_MAX_NA: f64 = 1.0;

struct Fixture {
    graph: SparseGraph,
    neurons: Vec<neuralcore::NeuronId>,
    spikes_by_step: Vec<Vec<neuralcore::NeuronId>>,
    synapse_count: usize,
    input_bytes: usize,
    spike_events: usize,
    coactive_edge_events: usize,
    post_only_edge_events: usize,
    fixture_sha256: String,
    topology_sha256: String,
}

struct RunResult {
    p50_step_ms: f64,
    p95_step_ms: f64,
    measured_duration_seconds: f64,
    measured_spike_events: usize,
    measured_visited_edges: usize,
    potentiated: usize,
    depressed: usize,
    final_state_sha256: String,
    final_topology_sha256: String,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("benchmark=hebbian_baseline");
    println!(
        "os={} arch={}",
        std::env::consts::OS,
        std::env::consts::ARCH
    );
    println!(
        "cpu_model={} total_ram_bytes={}",
        cpu_model(),
        total_ram_bytes().map_or_else(|| "unavailable".to_owned(), |bytes| bytes.to_string())
    );
    println!(
        "rustc={} cargo={}",
        command_version("rustc"),
        command_version("cargo")
    );
    println!("seed={SEED} warmup_steps={WARMUP_STEPS} measured_steps={MEASURED_STEPS}");

    for (neurons, fan_in) in [(100_usize, 10_usize), (1_000, 10), (1_000, 100)] {
        for density in [1_usize, 10, 50] {
            let first = run_fixture(neurons, fan_in, density)?;
            let second = run_fixture(neurons, fan_in, density)?;
            if first.final_state_sha256 != second.final_state_sha256
                || first.final_topology_sha256 != second.final_topology_sha256
            {
                return Err(std::io::Error::other("same-platform replay digest mismatch").into());
            }

            let fixture = build_fixture(neurons, fan_in, density)?;
            let expected = expected_fixture(neurons, fan_in, density);
            if fixture.input_bytes != expected.input_bytes
                || fixture.spike_events != expected.spike_events
                || fixture.coactive_edge_events != expected.coactive_edge_events
                || fixture.post_only_edge_events != expected.post_only_edge_events
                || fixture.fixture_sha256 != expected.sha256
            {
                return Err(std::io::Error::other(format!(
                    "frozen fixture mismatch: neurons={neurons} fan_in={fan_in} density={density}% bytes={} spikes={} coactive={} post_only={} sha256={}",
                    fixture.input_bytes,
                    fixture.spike_events,
                    fixture.coactive_edge_events,
                    fixture.post_only_edge_events,
                    fixture.fixture_sha256
                ))
                .into());
            }

            let measured_spike_events_per_second = if first.measured_duration_seconds > 0.0 {
                first.measured_spike_events as f64 / first.measured_duration_seconds
            } else {
                0.0
            };
            let processed_incoming_edges_per_second = if first.measured_duration_seconds > 0.0 {
                first.measured_visited_edges as f64 / first.measured_duration_seconds
            } else {
                0.0
            };
            let changed_updates_per_second = if first.measured_duration_seconds > 0.0 {
                (first.potentiated + first.depressed) as f64 / first.measured_duration_seconds
            } else {
                0.0
            };
            println!(
                "fixture=N{neurons}-K{fan_in}-D{density} neurons={neurons} synapses={} fan_in={fan_in} density_percent={density} input_bytes={} spike_events={} coactive_edge_events={} post_only_edge_updates={} fixture_sha256={} topology_sha256={} final_topology_sha256={} final_state_sha256={} p50_step_ms={:.6} p95_step_ms={:.6} measured_duration_seconds={:.6} measured_spike_events={} measured_spike_events_per_second={:.0} measured_visited_edges={} processed_incoming_edges_per_second={:.0} changed_updates_per_second={:.0} potentiated={} depressed={} peak_working_set_bytes={}",
                fixture.synapse_count,
                fixture.input_bytes,
                fixture.spike_events,
                fixture.coactive_edge_events,
                fixture.post_only_edge_events,
                fixture.fixture_sha256,
                fixture.topology_sha256,
                first.final_topology_sha256,
                first.final_state_sha256,
                first.p50_step_ms,
                first.p95_step_ms,
                first.measured_duration_seconds,
                first.measured_spike_events,
                measured_spike_events_per_second,
                first.measured_visited_edges,
                processed_incoming_edges_per_second,
                changed_updates_per_second,
                first.potentiated,
                first.depressed,
                peak_working_set_bytes()
                    .map_or_else(|| "unavailable".to_owned(), |bytes| bytes.to_string())
            );
        }
    }

    println!("note=informational_only_no_performance_threshold");
    Ok(())
}

fn build_fixture(
    neuron_count: usize,
    fan_in: usize,
    density_percent: usize,
) -> Result<Fixture, Box<dyn Error>> {
    if fan_in >= neuron_count {
        return Err(std::io::Error::other("fan-in must be smaller than neuron count").into());
    }

    let mut graph = SparseGraph::new();
    let mut neurons = Vec::with_capacity(neuron_count);
    for _ in 0..neuron_count {
        neurons.push(graph.add_neuron()?);
    }

    let synapse_count = neuron_count * fan_in;
    let mut canonical = String::new();
    canonical.push_str("NC-HEBB-BENCH-v1\n");
    canonical.push_str(&format!(
        "seed={SEED};neurons={neuron_count};synapses={synapse_count};indegree={fan_in};warmup=5;measured=100;density_percent={density_percent}\n"
    ));

    let mut topology = Sha256::new();
    for target_slot in 0..neuron_count {
        for offset in 1..=fan_in {
            let source_slot = (target_slot + offset) % neuron_count;
            let target = neurons[target_slot];
            let source = neurons[source_slot];
            let id = graph.add_synapse(source, target, SynapsePolarity::Excitatory, 0.5, 1)?;
            let synapse_slot = target_slot * fan_in + (offset - 1);
            canonical.push_str(&format!(
                "S,{synapse_slot},0,{source_slot},0,{target_slot},0,EXCITATORY,0.5000000000000000,1\n"
            ));
            topology.update(
                format!(
                    "T,{},{},{},{},{},{},{:?},1\n",
                    id.slot(),
                    id.generation(),
                    source.slot(),
                    source.generation(),
                    target.slot(),
                    target.generation(),
                    SynapsePolarity::Excitatory
                )
                .as_bytes(),
            );
        }
    }

    let mut spikes_by_step = Vec::with_capacity(TOTAL_STEPS as usize);
    let mut spike_events = 0_usize;
    for step in 0..TOTAL_STEPS {
        let mut spikes = Vec::new();
        for (slot, neuron) in neurons.iter().enumerate() {
            if selects_spike(SEED, step, slot as u64, density_percent) {
                spikes.push(*neuron);
                spike_events += 1;
                canonical.push_str(&format!("P,{step},{slot}\n"));
            }
        }
        spikes_by_step.push(spikes);
    }

    let mut coactive_edge_events = 0_usize;
    let mut post_only_edge_events = 0_usize;
    for spikes in &spikes_by_step {
        let active: std::collections::BTreeSet<_> = spikes.iter().copied().collect();
        for target in spikes {
            for synapse in graph.incoming_synapses(*target)? {
                if active.contains(&synapse.source) {
                    coactive_edge_events += 1;
                } else {
                    post_only_edge_events += 1;
                }
            }
        }
    }

    let input_bytes = canonical.len();
    let fixture_sha256 = hex_digest(&Sha256::digest(canonical.as_bytes()));
    let topology_sha256 = hex_digest(&topology.finalize());

    Ok(Fixture {
        graph,
        neurons,
        spikes_by_step,
        synapse_count,
        input_bytes,
        spike_events,
        coactive_edge_events,
        post_only_edge_events,
        fixture_sha256,
        topology_sha256,
    })
}

fn run_fixture(
    neuron_count: usize,
    fan_in: usize,
    density_percent: usize,
) -> Result<RunResult, Box<dyn Error>> {
    let mut fixture = build_fixture(neuron_count, fan_in, density_percent)?;
    let mut engine = HebbianEngine::new(HebbianConfig {
        eta: ETA,
        w_max_na: W_MAX_NA,
    })?;

    let mut latencies_ms = Vec::with_capacity(MEASURED_STEPS as usize);
    let mut measured_spike_events = 0_usize;
    let mut measured_visited_edges = 0_usize;
    let mut potentiated = 0_usize;
    let mut depressed = 0_usize;
    let mut measured_duration_seconds = 0.0_f64;

    for (index, spikes) in fixture.spikes_by_step.iter().enumerate() {
        let step = SimStep::new(index as u64);
        let started = Instant::now();
        for source in spikes {
            fixture.graph.schedule_spike(*source, step)?;
        }
        let report = engine.process_step(&mut fixture.graph, step, spikes)?;
        fixture
            .graph
            .drain_due(step.checked_add(1).ok_or("simulation step overflow")?)?;
        let elapsed = started.elapsed().as_secs_f64();

        if index as u64 >= WARMUP_STEPS {
            latencies_ms.push(elapsed * 1_000.0);
            measured_duration_seconds += elapsed;
            measured_spike_events += spikes.len();
            measured_visited_edges += report.visited_incoming_excitatory_count;
            potentiated += report.potentiated_count;
            depressed += report.depressed_count;
        }
    }

    let final_topology_sha256 = topology_digest(&fixture.graph, &fixture.neurons)?;
    if final_topology_sha256 != fixture.topology_sha256 {
        return Err(std::io::Error::other("Hebbian changed fixed graph topology").into());
    }
    let final_state_sha256 = state_digest(&fixture.graph, &fixture.neurons)?;

    Ok(RunResult {
        p50_step_ms: percentile(&mut latencies_ms.clone(), 0.50),
        p95_step_ms: percentile(&mut latencies_ms, 0.95),
        measured_duration_seconds,
        measured_spike_events,
        measured_visited_edges,
        potentiated,
        depressed,
        final_state_sha256,
        final_topology_sha256,
    })
}

fn selects_spike(seed: u64, step: u64, neuron_slot: u64, density: usize) -> bool {
    let mut value = seed
        ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15)
        ^ neuron_slot.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    value = (value ^ (value >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    value ^= value >> 31;
    value % 100 < density as u64
}

fn topology_digest(
    graph: &SparseGraph,
    neurons: &[neuralcore::NeuronId],
) -> Result<String, Box<dyn Error>> {
    let mut hash = Sha256::new();
    for target in neurons {
        for synapse in graph.incoming_synapses(*target)? {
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
) -> Result<String, Box<dyn Error>> {
    let mut hash = Sha256::new();
    for target in neurons {
        for synapse in graph.incoming_synapses(*target)? {
            hash.update(synapse.id.slot().to_le_bytes());
            hash.update(synapse.id.generation().to_le_bytes());
            hash.update(synapse.weight_na.to_bits().to_le_bytes());
        }
    }
    Ok(hex_digest(&hash.finalize()))
}

fn percentile(values: &mut [f64], percentile: f64) -> f64 {
    values.sort_by(f64::total_cmp);
    let index = ((values.len() - 1) as f64 * percentile).round() as usize;
    values[index]
}

fn hex_digest(bytes: &[u8]) -> String {
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        use std::fmt::Write;
        let _ = write!(output, "{byte:02x}");
    }
    output
}

fn cpu_model() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(contents) = std::fs::read_to_string("/proc/cpuinfo")
            && let Some(model) = contents.lines().find_map(|line| {
                line.strip_prefix("model name")
                    .and_then(|value| value.split_once(':').map(|(_, value)| value.trim()))
            })
        {
            return model.to_owned();
        }
    }
    #[cfg(target_os = "windows")]
    {
        if let Ok(output) = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)",
            ])
            .output()
            && output.status.success()
        {
            let value = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if !value.is_empty() {
                return value;
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        if let Ok(output) = std::process::Command::new("sysctl")
            .args(["-n", "machdep.cpu.brand_string"])
            .output()
            && output.status.success()
        {
            return String::from_utf8_lossy(&output.stdout).trim().to_owned();
        }
    }
    "unavailable".to_owned()
}

fn total_ram_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let contents = std::fs::read_to_string("/proc/meminfo").ok()?;
        let kib = contents.lines().find_map(|line| {
            line.strip_prefix("MemTotal:")
                .and_then(|value| value.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
        })?;
        return kib.checked_mul(1024);
    }
    #[cfg(target_os = "windows")]
    {
        let output = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                "(Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
            ])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        return String::from_utf8_lossy(&output.stdout).trim().parse().ok();
    }
    #[cfg(target_os = "macos")]
    {
        let output = std::process::Command::new("sysctl")
            .args(["-n", "hw.memsize"])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        return String::from_utf8_lossy(&output.stdout).trim().parse().ok();
    }
    #[allow(unreachable_code)]
    None
}

fn peak_working_set_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        let contents = std::fs::read_to_string("/proc/self/status").ok()?;
        let kib = contents.lines().find_map(|line| {
            line.strip_prefix("VmHWM:")
                .and_then(|value| value.split_whitespace().next())
                .and_then(|value| value.parse::<u64>().ok())
        })?;
        return kib.checked_mul(1024);
    }
    #[cfg(target_os = "windows")]
    {
        let command = format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id());
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-Command", &command])
            .output()
            .ok()?;
        if !output.status.success() {
            return None;
        }
        return String::from_utf8_lossy(&output.stdout).trim().parse().ok();
    }
    #[allow(unreachable_code)]
    None
}

fn command_version(command: &str) -> String {
    std::process::Command::new(command)
        .arg("--version")
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .unwrap_or_else(|| "unavailable".to_owned())
}

struct ExpectedFixture {
    input_bytes: usize,
    spike_events: usize,
    coactive_edge_events: usize,
    post_only_edge_events: usize,
    sha256: &'static str,
}

fn expected_fixture(neurons: usize, fan_in: usize, density: usize) -> ExpectedFixture {
    let (input_bytes, spike_events, coactive_edge_events, post_only_edge_events, sha256) =
        match (neurons, fan_in, density) {
            (100, 10, 1) => (
                50_633,
                106,
                8,
                1_052,
                "738a00b2d8741c372b890755b16ed2bfe437fb515e0bedcca2bbc240a926002e",
            ),
            (100, 10, 10) => (
                58_373,
                1_088,
                1_134,
                9_746,
                "75e68bc1eb1dfec8749eefa44f058de4136cb0ccf9d1c8996399a2e65c1db23e",
            ),
            (100, 10, 50) => (
                91_336,
                5_288,
                26_713,
                26_167,
                "cb7eda7ffbddafbab9803e8f44efe96dfddc7a96a40512d86786e063750bc467",
            ),
            (1_000, 10, 1) => (
                535_989,
                1_040,
                105,
                10_295,
                "27f3b3b1f45d9590df65b36c746e454da0fe39711fb7b3ab40fbf84d4b09c784",
            ),
            (1_000, 10, 10) => (
                619_359,
                10_477,
                10_494,
                94_276,
                "dceb49140591c3a119db24eb25818988bd48ef3f87c1ff71f0a2ac4353703de8",
            ),
            (1_000, 10, 50) => (
                989_889,
                52_384,
                261_152,
                262_688,
                "02df9c0f3e0ecb0797e209224676ad058304d48dd398046c3eeb317e1669ae6e",
            ),
            (1_000, 100, 1) => (
                5_376_191,
                1_040,
                1_018,
                102_982,
                "cdc09a80a7a260e2840d05c754f9a0b884dd77b52b6f6b9407c83ef88c4d4be3",
            ),
            (1_000, 100, 10) => (
                5_459_561,
                10_477,
                104_677,
                943_023,
                "fb3f53ddd5d0c3aaec4d367099283b63615607af1312f9cd6a3dfcdac08dc4c2",
            ),
            (1_000, 100, 50) => (
                5_830_091,
                52_384,
                2_613_054,
                2_625_346,
                "7fe30ec6962cfc5a9b29e94d50a0086eb12f4af71232578fef542147201919fe",
            ),
            _ => panic!("unknown frozen Hebbian benchmark fixture"),
        };
    ExpectedFixture {
        input_bytes,
        spike_events,
        coactive_edge_events,
        post_only_edge_events,
        sha256,
    }
}
