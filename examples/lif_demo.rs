use neuralcore::{LifNeuron, LifParameters, NeuronModel, run_sequence};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let parameters = LifParameters {
        dt_ms: 1.0,
        tau_m_ms: 10.0,
        resting_potential_mv: -65.0,
        reset_potential_mv: -65.0,
        threshold_potential_mv: -50.0,
        membrane_resistance_mohm: 100.0,
        refractory_period_ms: 2.0,
    };
    let mut neuron = LifNeuron::new(parameters, -65.0, 0.0)?;
    let inputs = [0.2; 20];
    let reports = run_sequence(&mut neuron, &inputs)?;
    let spikes: Vec<f64> = reports
        .iter()
        .filter_map(|report| report.spike.map(|spike| spike.timestamp_ms))
        .collect();

    println!(
        "model={} steps={} spikes={:?} final_time_ms={:.1} final_voltage_mv={:.6}",
        neuron.descriptor().model_id,
        reports.len(),
        spikes,
        neuron.state().simulation_time_ms,
        neuron.state().membrane_potential_mv
    );

    if spikes.len() != 1 || (spikes[0] - 14.0).abs() > 1.0e-12 {
        return Err("LIF demonstration did not match the frozen spike vector".into());
    }

    Ok(())
}
