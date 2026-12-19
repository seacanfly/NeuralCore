use std::time::Instant;

use neuralcore::{LifNeuron, LifParameters, NeuronModel, run_sequence};

const STEP_COUNT: usize = 1_000_000;
const REPETITIONS: usize = 5;
const CURRENT_PATTERN_NA: [f64; 4] = [0.05, 0.10, -0.05, 0.0];

fn main() {
    let parameters = LifParameters {
        dt_ms: 1.0,
        tau_m_ms: 10.0,
        resting_potential_mv: -65.0,
        reset_potential_mv: -65.0,
        threshold_potential_mv: -50.0,
        membrane_resistance_mohm: 100.0,
        refractory_period_ms: 2.0,
    };
    let inputs: Vec<f64> = (0..STEP_COUNT)
        .map(|index| CURRENT_PATTERN_NA[index % CURRENT_PATTERN_NA.len()])
        .collect();

    println!(
        "environment_os={} architecture={} steps={} repetitions={} current_pattern_na={:?}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        STEP_COUNT,
        REPETITIONS,
        CURRENT_PATTERN_NA
    );
    let mut throughputs = Vec::with_capacity(REPETITIONS);

    for repetition in 1..=REPETITIONS {
        let mut model = LifNeuron::new(parameters, -65.0, 0.0)
            .expect("canonical benchmark parameters are valid");
        let started = Instant::now();
        let reports = run_sequence(&mut model, &inputs)
            .expect("frozen benchmark input sequence must complete");
        let elapsed = started.elapsed();
        let spike_count = reports
            .iter()
            .filter(|report| report.spike.is_some())
            .count();
        let steps_per_second = STEP_COUNT as f64 / elapsed.as_secs_f64();
        throughputs.push(steps_per_second);
        let state = model.state();

        println!(
            "run={repetition} steps={STEP_COUNT} elapsed_ms={:.3} steps_per_second={:.0} spikes={spike_count} final_voltage_mv={:.9}",
            elapsed.as_secs_f64() * 1_000.0,
            steps_per_second,
            state.membrane_potential_mv
        );
    }

    throughputs.sort_by(f64::total_cmp);
    let median_steps_per_second = throughputs[REPETITIONS / 2];
    println!("median_steps_per_second={median_steps_per_second:.0}");
}
