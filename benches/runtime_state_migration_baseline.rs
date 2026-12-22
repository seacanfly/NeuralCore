//! Deterministic informational benchmark for the M05-004 module-state migrator.
//!
//! Emits CSV rows to stdout. Timing excludes fixture generation and correctness
//! checks. No filesystem persistence or runtime activation is involved.

use std::error::Error;
#[cfg(windows)]
use std::process::Command;
use std::time::{Duration, Instant};

use neuralcore::{
    ModuleStateDescriptor, ModuleStateMigrationTarget, ModuleStatePackage,
    RuntimeStateMigrationDefinition, RuntimeStateMigrationLimits, RuntimeStateMigrationRegistry,
};
use sha2::{Digest, Sha256};

const SEED: u8 = 0x4D;
const WARM_UPS: usize = 5;
const MEASURED: usize = 100;
const MODULE: &str = "org.neuralcore.bench.counter";
const INSTANCE: &str = "bench-instance-0001";
const CONTRACT: &str = "org.neuralcore.bench.counter.api";
const SCHEMA: &str = "org.neuralcore.bench.counter.state";

fn main() -> Result<(), Box<dyn Error>> {
    println!(
        "environment,os={},arch={},rustc={},cpu={},ram_total_bytes={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        option_env!("NEURALCORE_RUSTC_VERSION").unwrap_or("record-in-ci-log"),
        cpu_model(),
        total_memory_bytes()
    );
    println!(
        "input_bytes,output_bytes,path_steps,input_sha256,output_sha256,p50_us,p95_us,iterations"
    );

    let registry = build_registry()?;
    for size in [1_024usize, 65_536, 1_048_576] {
        let payload = fixture(size);
        let input_hash = digest(&payload);
        assert_eq!(input_hash, parse_sha256(expected_input_hash(size)));
        for steps in [0u16, 1, 4, 8] {
            let source_descriptor = ModuleStateDescriptor::new(
                MODULE, INSTANCE, "1.0.0", CONTRACT, 1, 0, SCHEMA, 1, 1, 1,
            )?;
            let source = ModuleStatePackage::new(source_descriptor, payload.clone())?;
            let target_version = 1 + steps;
            let target = ModuleStateMigrationTarget::new(
                MODULE,
                INSTANCE,
                "2.0.0",
                CONTRACT,
                1,
                0,
                SCHEMA,
                target_version,
            )?;
            let expected = transform(&payload, steps);
            let expected_hash = digest(&expected);
            assert_eq!(
                expected_hash,
                parse_sha256(expected_output_hash(size, steps))
            );

            let check =
                registry.migrate(&source, &target, RuntimeStateMigrationLimits::default())?;
            assert_eq!(check.payload(), expected);
            assert_eq!(check.report().output_sha256, expected_hash);
            assert_eq!(source.payload(), payload);

            let mut samples = Vec::with_capacity(MEASURED);
            for iteration in 0..(WARM_UPS + MEASURED) {
                let started = Instant::now();
                let migrated =
                    registry.migrate(&source, &target, RuntimeStateMigrationLimits::default())?;
                let elapsed = started.elapsed();
                if iteration >= WARM_UPS {
                    samples.push(elapsed);
                }
                assert_eq!(migrated.report().output_sha256, expected_hash);
            }
            assert_eq!(source.payload(), payload);
            let p50 = percentile(&samples, 0.50);
            let p95 = percentile(&samples, 0.95);
            println!(
                "{size},{size},{steps},{},{},{},{},{}",
                hex(&input_hash),
                hex(&expected_hash),
                p50.as_micros(),
                p95.as_micros(),
                MEASURED
            );
        }
    }
    Ok(())
}

fn build_registry() -> Result<RuntimeStateMigrationRegistry, Box<dyn Error>> {
    let mut registry = RuntimeStateMigrationRegistry::new();
    for version in 1..=9 {
        registry.register_validator(MODULE, SCHEMA, version, |_| Ok(()))?;
    }
    for step in 1..=8u16 {
        let xor = 0xA4u8 + step as u8;
        registry.register_migration(RuntimeStateMigrationDefinition::new(
            format!("bench-xor-v{step}-to-v{}", step + 1),
            MODULE,
            SCHEMA,
            step,
            step + 1,
            move |input| Ok(input.iter().map(|byte| byte ^ xor).collect()),
        )?)?;
    }
    registry.validate()?;
    Ok(registry)
}

fn fixture(size: usize) -> Vec<u8> {
    (0..size)
        .map(|index| (index.wrapping_mul(31) as u8).wrapping_add(SEED))
        .collect()
}

fn transform(input: &[u8], steps: u16) -> Vec<u8> {
    let mut output = input.to_vec();
    for step in 1..=steps {
        let xor = 0xA4u8 + step as u8;
        for byte in &mut output {
            *byte ^= xor;
        }
    }
    output
}

fn digest(input: &[u8]) -> [u8; 32] {
    Sha256::digest(input).into()
}

fn hex(input: &[u8; 32]) -> String {
    input.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn percentile(samples: &[Duration], quantile: f64) -> Duration {
    let mut ordered = samples.to_vec();
    ordered.sort_unstable();
    let rank = ((quantile * ordered.len() as f64).ceil() as usize).clamp(1, ordered.len());
    ordered[rank - 1]
}

fn expected_input_hash(size: usize) -> &'static str {
    match size {
        1_024 => "e716a03d070f20cff7a3f3b8888a4cdff436065d77d75ce9d357144b1e0d118f",
        65_536 => "f6bf1afdd95d45b81dc8c60d274f4fecb49579da144893d6f513977e9c16c23c",
        1_048_576 => "1414d2af8236a70343d03130218194d30ff49ad094579d7c5d11484d27899190",
        _ => panic!("unfrozen benchmark payload size"),
    }
}

fn expected_output_hash(size: usize, steps: u16) -> &'static str {
    match (size, steps) {
        (1_024, 0) => "e716a03d070f20cff7a3f3b8888a4cdff436065d77d75ce9d357144b1e0d118f",
        (1_024, 1) => "51b718b7eb44d5b97606df8de90672345d1bb5f0b2ed7b9a60b397c5d6182db4",
        (1_024, 4) => "7a21c30b677b952b16bdf516bc07fe8224aaa851ccc71abedd1aa271ff8121f2",
        (1_024, 8) => "e035d799885b255124f766a88c51656bacc055e7a42de440709b4a6762110268",
        (65_536, 0) => "f6bf1afdd95d45b81dc8c60d274f4fecb49579da144893d6f513977e9c16c23c",
        (65_536, 1) => "a5c4b967a1dad7efd5b11b8beac032b9cdbe6724d8f826268728e62edf1bebdd",
        (65_536, 4) => "936a3f20ca1009c4403e106b521001b39df89adc402f76a3710af00d8eba5be4",
        (65_536, 8) => "09b55b6c22da03b589994d253ef45f345a26d7a3a92a18bb8ce9ccd358b40e6f",
        (1_048_576, 0) => "1414d2af8236a70343d03130218194d30ff49ad094579d7c5d11484d27899190",
        (1_048_576, 1) => "56d52970ca7c826d0cde612264051338e66911f4d02d5579baf0a2f76cb3209a",
        (1_048_576, 4) => "012b074bad381f860a97e39a6f4ebd8d3fb94f43e54923fcfedb8a612144024a",
        (1_048_576, 8) => "1d6457ccbc53b92ee05db09afa29705cae971dbae45de3fdb186172feb233926",
        _ => panic!("unfrozen benchmark case"),
    }
}

fn parse_sha256(hex: &str) -> [u8; 32] {
    let mut digest = [0; 32];
    for (index, pair) in hex.as_bytes().as_chunks::<2>().0.iter().enumerate() {
        let digit = |byte: u8| match byte {
            b'0'..=b'9' => byte - b'0',
            b'a'..=b'f' => byte - b'a' + 10,
            _ => panic!("invalid frozen SHA-256"),
        };
        digest[index] = digit(pair[0]) * 16 + digit(pair[1]);
    }
    digest
}

#[cfg(target_os = "linux")]
fn cpu_model() -> String {
    std::fs::read_to_string("/proc/cpuinfo")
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
fn total_memory_bytes() -> String {
    std::fs::read_to_string("/proc/meminfo")
        .ok()
        .and_then(|text| {
            text.lines().find_map(|line| {
                let (key, value) = line.split_once(':')?;
                if key.trim() != "MemTotal" {
                    return None;
                }
                value
                    .split_whitespace()
                    .next()?
                    .parse::<u64>()
                    .ok()
                    .map(|kb| kb * 1024)
            })
        })
        .map(|bytes| bytes.to_string())
        .unwrap_or_else(|| "unavailable".to_owned())
}

#[cfg(windows)]
fn total_memory_bytes() -> String {
    Command::new("powershell")
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[string](Get-CimInstance Win32_ComputerSystem).TotalPhysicalMemory",
        ])
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_owned())
        .filter(|value| value.parse::<u64>().is_ok())
        .unwrap_or_else(|| "unavailable".to_owned())
}

#[cfg(not(any(target_os = "linux", windows)))]
fn total_memory_bytes() -> String {
    "unavailable".to_owned()
}
