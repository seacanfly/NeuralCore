# M02-001 Frozen LIF Reference Vectors and Benchmark Procedure

> Version: 1.0.0
> Status: FROZEN before implementation
> Task: M02-001
> Numerical contract: `docs/decisions/ADR-014-lif-discrete-time-semantics.md`

## 1. Frozen canonical configuration

| Parameter | Value | Unit |
|---|---:|---|
| Integration step (`dt_ms`) | 1.0 | ms |
| Membrane time constant (`tau_m_ms`) | 10.0 | ms |
| Resting potential (`E_L`) | -65.0 | mV |
| Reset potential (`V_reset`) | -65.0 | mV |
| Threshold potential (`V_th`) | -50.0 | mV |
| Membrane resistance (`R_m`) | 100.0 | MΩ |
| Refractory period | 2.0 | ms |
| Initial membrane potential | -65.0 | mV |
| Initial simulation time | 0.0 | ms |

Input current is constant during each step and expressed in nA. All state calculations use f64.

## 2. Reference equation

For a constant current `I` over an active interval of duration `h`:

```text
V_inf = E_L + R_m * I
V(t+h) = V_inf + (V(t) - V_inf) * exp(-h / tau_m)
```

The equation is evaluated using the exact exponential solution, not forward Euler. The reference values below were computed directly from this equation. Floating-point comparison uses absolute voltage error <= 1e-5 mV.

Spike semantics are discrete: compare the resulting endpoint voltage with the threshold using `>=`. If it reaches or exceeds threshold, emit one spike timestamped at the step endpoint, then reset to -65.0 mV. The step endpoint timestamp is intentional; do not interpolate a sub-step crossing in M02.

## 3. Frozen reference vectors

### 3.1 Passive leak and subthreshold response

| Case | Initial V (mV) | Current (nA) | Active interval (ms) | Expected V before threshold handling (mV) | Expected spike |
|---|---:|---:|---:|---:|---|
| Rest at equilibrium | -65.0 | 0.0 | 1.0 | -65.000000000000000 | No |
| Leak toward rest | -52.0 | 0.0 | 1.0 | -53.237113565532525 | No |
| Small depolarizing current | -65.0 | 0.05 | 1.0 | -64.524187090179800 | No |
| Small hyperpolarizing current | -65.0 | -0.05 | 1.0 | -65.475812909820200 | No |
| Constant depolarizing current | -65.0 | 0.2 | 1.0 | -63.096748360719190 | No |

### 3.2 Accumulation and threshold

With a constant 0.2 nA current on each 1 ms step:

| Step endpoint | Expected V before threshold handling (mV) | Expected event |
|---:|---:|---|
| 13 ms | -50.450635860680250 | No spike |
| 14 ms | -49.931939278832130 | Spike at 14.0 ms, then reset to -65.0 mV |

The threshold-boundary pair avoids relying on bit-identical `exp` results across Windows and Linux while still testing both sides of the frozen `>=` comparison:

| Current (nA) | Expected endpoint V (mV) | Expected event |
|---:|---:|---|
| 1.57624 | -50.000093180500090 | No spike (strictly below threshold) |
| 1.57625 | -49.999998017918120 | Spike at 1.0 ms, then reset (at/above threshold within the 1e-5 mV reference tolerance) |

The implementation must use `V_next >= V_th`; do not add a tolerance or epsilon to the runtime threshold comparison. The vector pair tests the transition robustly across the frozen OS targets.

### 3.3 Supra-threshold and refractory behavior

For 2.0 nA input, initial voltage -65.0 mV and the canonical parameters:

- The first step reaches -45.967483607191900 mV before threshold handling; emit a spike at 1.0 ms and reset to -65.0 mV.
- With a 2.0 ms refractory period, steps ending at 2.0 ms and 3.0 ms remain at -65.0 mV and ignore input.
- The step from 3.0 ms to 4.0 ms integrates the full 1.0 ms active interval, reaches -45.967483607191900 mV, emits a spike at 4.0 ms and resets.
- `refractory_until_ms` after the first spike is 3.0 ms.

For a partial refractory boundary, set the refractory deadline to 2.5 ms and evaluate a step from 2.0 to 3.0 ms with 2.0 nA input. Only 0.5 ms is active; expected endpoint voltage is -55.245884900142805 mV and no spike is emitted.

### 3.4 Time-step boundary

For 0.2 nA current from -65.0 mV:

| Active interval | Expected endpoint before threshold handling | Expected event |
|---:|---:|---|
| 10 ms (= tau) | -52.357588823428850 mV | No spike |
| 20 ms (> tau) | -47.706705664732254 mV | Spike at 20 ms, then reset |

This case verifies exponential stability for a step larger than the membrane time constant and confirms that threshold handling follows the integrated endpoint.

## 4. Mandatory boundary and error cases

- `dt_ms` below, equal to and above `tau_m_ms`.
- Zero refractory period; the model may emit at most one spike per step.
- Refractory interval fully covers a step.
- Step ends exactly at the refractory deadline.
- Step crosses the refractory deadline and integrates only the active remainder.
- Negative current hyperpolarizes the membrane.
- NaN and positive/negative Infinity in every numeric parameter and input are rejected.
- Non-positive dt, tau or resistance; negative refractory duration; threshold not above rest/reset; initial voltage at/above threshold; negative initial time are rejected.
- A finite but excessively large input that overflows an intermediate (for example `f64::MAX` current multiplied by 100 MΩ) returns a numerical-overflow error.
- Simulation-time or refractory-deadline overflow returns a typed error.
- A positive dt that cannot advance f64 simulation time, or a positive refractory duration that cannot advance its deadline at the current timestamp magnitude, returns a typed error and leaves state unchanged.
- Every rejected step leaves membrane voltage, simulation time, refractory deadline and spike history unchanged.

## 5. Determinism and interface tests

- Run the same fixed input sequence 100 times from the same initial state; state snapshots and spike timestamps must be identical on each target.
- Run a fake non-LIF implementation through the generic batch runner; the runner must not depend on LIF-specific types.
- Batch output must match the concatenation of equivalent single-step calls.
- Batch failure is sequential and step-transactional, not whole-batch atomic: test failure at a selected index, assert prior steps remain committed, the failing step is unchanged, later inputs are skipped, and the error reports the failing index.
- Reset must restore the explicitly supplied voltage/time and clear the refractory deadline and spike counter.

## 6. Informational performance baseline

Use exactly 1,000,000 steps. For zero-based step index n, select current from the repeating four-value pattern `[0.05, 0.10, -0.05, 0.0]` nA using `pattern[n % 4]`. This sequence exercises depolarizing, hyperpolarizing and zero-current input without intending to trigger spikes under the canonical parameters.

Implement the benchmark as a stable custom Cargo bench target (`harness = false`) with no third-party dependency. Run it using:

```text
cargo bench --bench lif_baseline --locked
```

Record:
- exact compiler and Cargo versions;
- OS/runner and CPU architecture;
- parameter values and input sequence definition;
- total elapsed time and steps/second;
- spike count and final voltage;
- at least five repetitions and median throughput.

The timer starts after model and input-vector construction and includes the batch runner plus allocation of the returned per-step reports. It excludes input-vector construction and model construction. No throughput threshold is imposed in M02. Report measurements as an engineering baseline only; do not extrapolate to networks or large neuron counts.

## 7. Pass criteria

All numerical vectors meet absolute error <= 1e-5 mV; all event, reset, refractory, error-transactionality and determinism cases pass; the generic runner accepts a fake neuron model; exact-head Windows/Linux CI and a fresh-checkout repeat pass. No threshold or expected value may be changed after observing implementation results.
