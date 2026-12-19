# M02 Gate Review — Single-neuron LIF dynamics

- Milestone: M02 / V0.2
- Task: M02-001
- Decision: ACCEPTED
- Review date: 2026-12-20
- PR: #9 — `feat: implement deterministic single-neuron LIF model`
- Tested implementation head: `84652b6b6fd9338a7ccc16ac1373f8345d5ad206`
- Final PR head before this status-evidence refresh: `394d0eb487c447e4500e4edb7b1e75286c9dcbf2` (documentation/status/validator changes only after the tested implementation head)
- Frozen contract: ADR-014 and `docs/benchmarks/M02-001-lif-reference-vectors.md` v1.0.0

## 1. Gate decision

**ACCEPTED**

AI Verifier PASS. AI Gate Manager ACCEPTED. All mandatory M02-001 acceptance criteria passed on the exact PR head in fresh Windows and Linux GitHub-hosted workspaces. The implementation remains limited to one LIF neuron, its replaceable model contract and a generic sequence runner. No M03+ capability is included.

## 2. Exact-head CI evidence

| Workflow | Run | Result |
|---|---|---|
| Rust CI | [50534950415](https://github.com/seacanfly/NeuralCore/actions/runs/50534950415) | Ubuntu 24.04 and Windows 2025 both success |
| Documentation CI | [50534950527](https://github.com/seacanfly/NeuralCore/actions/runs/50534950527) | Ubuntu and Windows both success on implementation head |
| Final PR-head Rust CI | [50535585872](https://github.com/seacanfly/NeuralCore/actions/runs/50535585872) | Ubuntu and Windows both success on `394d0eb487c447e4500e4edb7b1e75286c9dcbf2` |
| Final PR-head Documentation CI | [50535585853](https://github.com/seacanfly/NeuralCore/actions/runs/50535585853) | Ubuntu and Windows both success on `394d0eb487c447e4500e4edb7b1e75286c9dcbf2` |

Both Rust runners checked out exact PR head `84652b6b6fd9338a7ccc16ac1373f8345d5ad206` into fresh workspaces. Rust and Cargo were `1.100.1`; the CI completed format, all-target compilation, Clippy with warnings denied, unit/integration tests, rustdoc, all-target build, CLI smoke, LIF demo, benchmark and post-run checkout verification.

Documentation validation passed on both OS targets:
- 55 required files present.
- Milestone sequence exactly M00 through M17.
- All local Markdown links resolve within the repository.
- M02 task, ADR, reference vectors, code artifacts and CI commands are required and validated.

## 3. Test evidence

| Test group | Result per OS |
|---|---:|
| LIF/domain unit tests | 30 passed, 0 failed |
| CLI integration tests | 3 passed, 0 failed |
| Replaceable-neuron/batch integration tests | 6 passed, 0 failed |
| Public API integration tests | 2 passed, 0 failed |
| Total executed tests | 41 passed, 0 failed |

Coverage includes:
- Analytic resting leak, subthreshold and negative-current response.
- Constant-current integration at step 1 and step 13; threshold spike at step 14.
- Below/above-threshold boundary pair and endpoint spike timestamp.
- Reset, full-step refractory, exact refractory expiry and partial-step refractory.
- dt below/equal/above tau; zero refractory; at most one spike per step.
- Invalid parameters, NaN/Infinity, intermediate overflow, time overflow, f64 time-resolution and refractory-deadline limits, spike-counter overflow and transactional failure.
- Batch partial-progress semantics, a fake non-LIF model, trait-object execution and batch/single-step equivalence.
- 100 repeated identical sequences with identical outputs and final state.

## 4. Demonstration and informational benchmark

The deterministic example produced:

```text
model=neuralcore.lif steps=20 spikes=[14.0] final_time_ms=20.0 final_voltage_mv=-58.406401
```

The benchmark executed exactly 1,000,000 steps per repetition, five repetitions per OS, with zero spikes and final voltage `-62.873444036 mV`. Median throughput:

| Runner | Median steps/second |
|---|---:|
| Ubuntu 24.04 x86_64 | 27,149,786 |
| Windows 2025 x86_64 | 40,114,084 |

These values are informational only. The timer includes the batch runner and per-step report allocation, excludes model/input-vector construction, and establishes no performance threshold or network-scale claim.

## 5. Independent verifier review

AI Verifier reviewed the PR diff, task/ADR/vector alignment, public API, equations, state transitions, validation/error paths, tests, CI and scope boundaries.

Verifier findings:
- Exact exponential update matches the frozen equation for piecewise-constant input.
- Threshold comparison is `>=`; timestamps are step-end quantized; reset and refractory semantics match ADR-014.
- Failed individual steps are transactional; batch execution is sequential and returns prior completed reports plus the zero-based failing index.
- The replaceable `NeuronModel` contract is exercised by a fake non-LIF implementation and a trait object.
- No third-party Rust dependency, unsafe code, secret, generated binary, graph, synapse, plasticity, learning, cognition or hot-swap implementation was added.
- No unresolved acceptance blocker remains.

**AI Verifier: PASS.**

## 6. Acceptance criteria

- [x] Frozen analytic vectors and absolute tolerance <= 1e-5 mV.
- [x] LIF threshold, spike timestamp, reset and refractory behavior.
- [x] Full-step, exact-deadline and partial-step refractory boundaries.
- [x] dt/tau, zero refractory, negative current and validation/error boundaries.
- [x] Transactional single-step errors and explicit batch partial progress.
- [x] Determinism repeated 100 times.
- [x] Generic runner accepts a fake non-LIF model and trait object.
- [x] Public API, units and error behavior documented.
- [x] Windows/Linux exact-head CI, including demo and benchmark, passed.
- [x] Fresh exact-head checkout verified on both OS targets.
- [x] No unnecessary dependency, unsafe code or out-of-scope feature.

## 7. Decision and next dependency

M02-001 is ACCEPTED and merged by PR #9 at main commit `47652a6435f17e32b47500f465ce902c9fbcc3eb`. The final PR head `394d0eb487c447e4500e4edb7b1e75286c9dcbf2` passed exact-head Rust CI `50535585872` and Documentation CI `50535585853` on both OS. Post-merge Rust CI `50535697905`, Documentation CI `50535697778` and Repository Backup `50535697839` all passed on the merge commit; backup artifact `17327794960` restored to the exact HEAD. M03 sparse graph planning is unlocked; implementation remains blocked until its own task brief, data model, reference tests and acceptance criteria are frozen.

Decision record is this file; the PR integration commit is recorded in the project ledger after merge.


## 8. Post-merge integration evidence

| Workflow | Run | Result |
|---|---|---|
| Main Rust CI | [50535697905](https://github.com/seacanfly/NeuralCore/actions/runs/50535697905) | Windows／Linux success on `47652a6435f17e32b47500f465ce902c9fbcc3eb` |
| Main Documentation CI | [50535697778](https://github.com/seacanfly/NeuralCore/actions/runs/50535697778) | Windows／Linux success on the same main commit |
| Main Repository Backup | [50535697839](https://github.com/seacanfly/NeuralCore/actions/runs/50535697839) | Artifact `17327794960`; verified clean restore to exact main HEAD |

M02 is fully integrated. M03 is unlocked for planning only.
