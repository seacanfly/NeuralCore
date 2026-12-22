//! Deterministic informational benchmark for the M05-004 module-state migrator.
//!
//! Emits CSV rows to stdout. Timing excludes fixture generation and correctness
//! checks. No filesystem persistence or runtime activation is involved.

use std::error::Error;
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
        "environment,os={},arch={},rustc={},cpu={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        option_env!("NEURALCORE_RUSTC_VERSION").unwrap_or("record-in-ci-log"),
        cpu_model()
    );
    println!("size_bytes,path_steps,input_sha256,output_sha256,p50_us,p95_us,iterations");

    let registry = build_registry()?;
    for size in [1_024usize, 65_536, 1_048_576] {
        let payload = fixture(size);
        let input_hash = digest(&payload);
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
                "{size},{steps},{},{},{},{},{}",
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

fn cpu_model() -> String {
    #[cfg(target_os = "linux")]
    {
        if let Ok(cpuinfo) = std::fs::read_to_string("/proc/cpuinfo") {
            if let Some(model) = cpuinfo
                .lines()
                .find_map(|line| line.strip_prefix("model name\t: ").map(str::to_owned))
            {
                return model.replace(',', ";");
            }
        }
    }
    "unavailable".to_owned()
}
