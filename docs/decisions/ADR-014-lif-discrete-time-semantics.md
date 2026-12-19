# ADR-014 — LIF discrete-time integration and spike semantics

- Status: Accepted for M02-001
- Date: 2026-12-20
- Decision owners: AI Technical Lead under GOV-AUTONOMY-001
- Related task: `tasks/M02-001-lif-neuron-dynamics.md`
- Frozen reference: `docs/benchmarks/M02-001-lif-reference-vectors.md`

## Context

M02 is the first executable neural capability. Its behavior must be deterministic, unit-explicit, independently testable and reproducible across the frozen Windows/Linux targets. The project already requires LIF membrane leak, threshold, spike, reset and refractory behavior, but it does not prescribe the numerical integration or event timestamp semantics.

## Decision

### 1. Units and numeric type

- Use `f64` for membrane state, parameters, time and intermediate calculations.
- Time and duration are milliseconds (ms).
- Membrane voltage and voltage parameters are millivolts (mV).
- Input current is nanoamperes (nA).
- Membrane resistance is megaohms (MΩ); MΩ multiplied by nA yields mV.
- Input current is piecewise constant over each integration interval.

### 2. Exact exponential integration

For a constant input current (I) over an active interval (h):

```text
V_inf = E_L + R_m * I
V_next = V_inf + (V_current - V_inf) * exp(-h / tau_m)
```

Use the exact exponential solution. Do not use forward Euler in M02. During a normal step, h equals dt. If the step crosses the refractory deadline, h is only the active remainder after that deadline.

### 3. Threshold and timestamp semantics

- Evaluate threshold at the end of each configured integration step.
- If `V_next >= V_threshold`, emit exactly one spike for that step.
- Timestamp the spike at the step endpoint (`t + dt)); do not interpolate a sub-step crossing in M02.
- Reset membrane voltage to `V_reset` after emitting the spike.
- At most one spike may be emitted per step, including when refractory period is zero.
- The timestamp is quantized to the configured step resolution. Higher temporal resolution is obtained by reducing `dt_ms`, not by silently changing timestamp semantics.

### 4. Refractory semantics

- Store an absolute `refractory_until_ms` deadline.
- During the refractory interval, clamp membrane voltage to `V_reset` and ignore input current.
- If the full step ends at or before the deadline, do not integrate any portion of that step.
- If the step crosses the deadline, integrate only the interval after the deadline, starting from `V_reset`.
- On a spike at time (t_s), set `refractory_until_ms = t_s + refractory_period_ms`.

### 5. Validation and state mutation

- Every public numeric parameter and input must be finite.
- dt, tau and resistance must be greater than zero; refractory duration must be non-negative.
- Threshold must be strictly above resting and reset potentials.
- Initial voltage must be below threshold; initial time must be non-negative.
- Check all intermediate values, resulting voltage, next simulation time and refractory deadline for non-finite overflow. Require `t + dt > t` at f64 resolution; a positive refractory period must produce a representably later deadline. Otherwise return a typed numerical error before mutation.
- A failed step is transactional: return a typed error and leave all state, time and spike counter unchanged; no event is returned for the failed step.
- The batch runner is sequential and step-transactional, not whole-batch atomic. If step k fails, earlier successful steps remain committed, step k is unchanged, later inputs are skipped, and the error identifies k.
- Negative input current is valid and hyperpolarizes the membrane.

## Rationale

The exact exponential solution is closed-form for constant current within a step, avoids Euler integration error and provides deterministic analytic reference vectors. Endpoint spike timestamps and at-most-one-spike-per-step semantics are explicit, easy to reproduce and align with a fixed-step baseline. Refractory deadlines use absolute time so a step that crosses the deadline can integrate only its active remainder without rounding the refractory duration to an integer number of steps.

## Consequences

- M02 can compare membrane voltages against analytic vectors with a frozen absolute tolerance.
- Spike timing resolution is limited by `dt_ms`; this is a deliberate M02 trade-off, not a claim of continuous-time event precision.
- A future requirement for interpolated spike times or multiple spikes per step must be proposed as a new ADR and accompanied by new reference vectors before implementation.
- No third-party numerical library is required.
- Batch APIs have explicit partial-progress semantics; callers must not assume rollback of earlier successful steps.
- This decision does not authorize synapses, graph propagation, STDP, learning or hot-swap runtime work.
