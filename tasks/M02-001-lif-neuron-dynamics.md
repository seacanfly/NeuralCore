# M02-001 — LIF neuron dynamics and replaceable neuron-model contract

- Task ID: M02-001
- Milestone: M02 / V0.2
- Status: ACCEPTED and MERGED — PR #9 squash merge `47652a6435f17e32b47500f465ce902c9fbcc3eb`; all M02-001 criteria passed, AI Verifier PASS, M02 Gate Review ACCEPTED, post-merge Windows/Linux CI and Repository Backup PASS.
- Owner: Project owner (routine execution delegated to AI by GOV-AUTONOMY-001)
- Risk: R2 numerical/API contract; AI Technical Lead owns the delegated design, AI Verifier checks the frozen reference behavior.
- Allowed scope: one isolated neuron model, its replaceable public contract, single-step/batch simulation helper, deterministic tests, a small reproducible demo and an informational performance baseline.

## Prerequisites

- M01 / V0.1 ACCEPTED and merged in PR #7; see `docs/gates/M01_GATE_REVIEW_2026-12-20.md`.
- M02 numerical contract frozen in `docs/decisions/ADR-014-lif-discrete-time-semantics.md`.
- Reference vectors and thresholds frozen in `docs/benchmarks/M02-001-lif-reference-vectors.md`.
- M02 acceptance recorded in `docs/gates/M02_GATE_REVIEW_2026-12-20.md`.
- No synapse, graph, propagation or plasticity implementation is part of this task.

## Objective

Implement the first executable neural capability: a deterministic, numerically testable Leaky Integrate-and-Fire (LIF) neuron behind a replaceable `NeuronModel` contract. The implementation must expose both one-step updates and a batch sequence runner without coupling callers to the LIF concrete type.

## Frozen numerical contract

- State and calculations use IEEE-754 `f64`.
- Time and duration: milliseconds (ms).
- Membrane potential and voltage parameters: millivolts (mV).
- Input current: nanoamperes (nA).
- Membrane resistance: megaohms (MΩ); MΩ × nA = mV.
- Input current is piecewise constant over each integration interval.
- Exact exponential integration is used for a constant current during an active interval:
  `V_inf = E_L + R_m * I`
  `V(t + h) = V_inf + (V(t) - V_inf) * exp(-h / tau_m)`
- The configured `dt_ms` is the normal simulation step. The membrane equation is integrated exactly over the active portion of that step; no Euler approximation is used.
- Threshold is evaluated at the step endpoint. A spike timestamp is the endpoint time `t + dt_ms`; spike time is therefore quantized to the configured step. At most one spike is emitted per step. Do not interpolate a sub-step crossing in M02.
- On spike: emit one event, set membrane potential to `V_reset`, and set `refractory_until_ms = spike_time_ms + refractory_period_ms`.
- During the refractory interval, hold voltage at `V_reset` and ignore current. If a step crosses the refractory end, integrate only the remaining active portion of that step.
- Simulation time advances by the full configured `dt_ms` after a successful step. If adding positive `dt_ms` does not produce a strictly later representable f64 timestamp, return a typed numerical error without mutation. A positive refractory duration must likewise produce a representable deadline strictly later than the spike timestamp.
- A failed step is transactional: no voltage, time, refractory state or spike counter is mutated; a spike event is returned only after a successful state commit. The batch runner is sequential, not whole-batch atomic: if step k fails, earlier successful steps remain committed, step k leaves state unchanged, later inputs are not processed, and the error identifies k.

## Parameters and validation

Required parameters:
- `dt_ms`: finite and greater than zero.
- `tau_m_ms`: finite and greater than zero.
- `resting_potential_mv`: finite.
- `reset_potential_mv`: finite and below threshold.
- `threshold_potential_mv`: finite and strictly greater than both resting and reset potentials.
- `membrane_resistance_mohm`: finite and greater than zero.
- `refractory_period_ms`: finite and greater than or equal to zero.

Initial voltage and simulation time must be finite; initial voltage must be below threshold and simulation time must be non-negative. Input current must be finite. Every intermediate and resulting voltage/time/refractory deadline must remain finite. Overflow or invalid input returns a typed error without partially mutating state. Negative current is valid and produces inhibitory hyperpolarization.

## In scope

1. Public, replaceable `NeuronModel` trait and stable domain types for model state, step result, spike event and typed errors.
2. `LifParameters` with the frozen units and validation above.
3. `LifNeuron` implementation using the frozen exact exponential update.
4. Single-step API and a generic batch/sequence runner that accepts any `NeuronModel` implementation.
5. Optional membrane-voltage trace through the returned per-step reports; spike timestamps are always available in step reports.
6. Reset/reinitialization API with explicit initial voltage and start time; reset clears the refractory deadline and spike counter. Step reports are caller-owned and are not retained by the model.
7. Unit tests, public API integration tests and a fake second neuron implementation proving the runner is not coupled to LIF.
8. A deterministic demonstration and an informational throughput baseline; no performance threshold is claimed in M02.
9. Build/API documentation and an implementation report with exact commands, outputs and CI links.

## Explicitly out of scope

- Synapses, neuron IDs, graph storage, event propagation or network simulation.
- STDP, Hebbian learning, homeostasis, structural plasticity or reward.
- Knowledge/concept layers, memory, replay, prediction or external model APIs.
- Runtime plugin loading, state migration or hot-swap implementation.
- GPU, SIMD, parallel simulation or performance claims at large scale.
- Changing the frozen equations, units, threshold timestamp semantics or tolerances after observing test results.

## Mandatory acceptance criteria

- [x] Frozen analytic reference vectors match within absolute error <= 1e-5 mV.
- [x] Resting leak, subthreshold response, constant-current integration, accumulated threshold crossing, below/above-threshold boundary pair, supra-threshold, spike timestamp and reset behavior pass.
- [x] Refractory tests cover full-step refractory, a step ending exactly at refractory expiry, and a step that crosses refractory expiry.
- [x] Boundary tests cover dt below/equal/above tau, zero refractory, negative current, invalid parameters, NaN, Infinity, intermediate overflow, simulation-time overflow and time/refractory values below f64 resolution.
- [x] Invalid/overflow steps leave all state unchanged.
- [x] Repeated identical configuration/input sequences produce identical state and spike outputs for 100 repetitions on each target.
- [x] A fake non-LIF `NeuronModel` runs through the same batch runner without changing the caller.
- [x] Public API and units are documented; no hidden unit conversions.
- [x] Windows 2025 MSVC and Ubuntu 24.04 CI pass fmt/check/Clippy/test/doc/build/demo and the M02-specific benchmark smoke.
- [x] Fresh exact-head checkout on both OS targets reproduces the frozen tests.
- [x] No unnecessary third-party dependency, unsafe code, secret, generated binary or out-of-scope neural feature is introduced.
- [x] AI Verifier independently checks equations, reference vectors, state-transition semantics, tests, diff and exact-head CI; AI Gate Manager records M02 ACCEPTED only after all mandatory criteria pass.

## Frozen environment and validation

- Rust toolchain: 1.100.1 stable; Edition 2024; MSRV 1.100.
- Windows: windows-2025 / x86_64-pc-windows-msvc.
- Linux: ubuntu-24.04 / x86_64-unknown-linux-gnu.
- Third-party Rust dependencies: none planned.
- Numerical vectors and expected values: `docs/benchmarks/M02-001-lif-reference-vectors.md`.
- Numerical and event semantics: `docs/decisions/ADR-014-lif-discrete-time-semantics.md`.

## Verification plan

Run the M01 frozen commands plus all M02 unit/integration tests. Run the demo and `cargo bench --bench lif_baseline --locked` on both OS targets; benchmark exactly 1,000,000 steps using the frozen repeating current sequence, record exact toolchain, runner, elapsed time and steps/second, and report numbers as observations only (no pass threshold). Repeat the deterministic input sequence 100 times. Verify the exact PR head is checked out in fresh CI workspaces.

## Execution protocol

M02-001 is ACCEPTED by `docs/gates/M02_GATE_REVIEW_2026-12-20.md`. Exact-head Documentation CI run `50534950527` and Rust CI run `50534950415` passed on Windows and Linux for implementation head `84652b6b6fd9338a7ccc16ac1373f8345d5ad206`. The final documentation-only PR head `394d0eb487c447e4500e4edb7b1e75286c9dcbf2` passed exact-head Documentation CI `50535585853` and Rust CI `50535585872` on Windows/Linux. PR #9 merged as `47652a6435f17e32b47500f465ce902c9fbcc3eb`; post-merge Documentation CI `50535697778`, Rust CI `50535697905` and Repository Backup `50535697839` all passed. Backup artifact `17327794960` restored to the exact main HEAD. The frozen equations, units, numerical vectors and pass thresholds remain unchanged. Do not add graph, synapse, learning or cognition code; those are later milestones.
