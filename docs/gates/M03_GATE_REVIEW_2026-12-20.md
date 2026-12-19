# M03 Gate Review — Sparse graph and deterministic spike-event propagation

- Milestone: M03 / V0.3
- Task: M03-001
- Decision: ACCEPTED
- Review date: 2026-12-20
- PR: #11 — `feat: implement sparse graph and deterministic event propagation` (merged)
- Main merge commit: `f5537ed2581bad56cc1555b5d57c4946ad346d1c`
- Implementation branch: `feat/M03-001-sparse-graph`
- Tested implementation head: `8804c06915b742a89405b77ad5661efacdadd305`
- Fresh-checkout repeat head: `e2d410b9d8de551718d330075d76f2d0cb991714` (docs-only delta; source/build/test tree unchanged)
- Frozen contract: ADR-015 and `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md` v1.0.0

## 1. Gate decision

**ACCEPTED**

AI Verifier: PASS. AI Gate Manager: ACCEPTED. All mandatory M03-001 acceptance criteria passed on exact-head Windows/Linux CI and a separate fresh-checkout repeat on the identical implementation source tree. The implementation is limited to graph-local generation-safe IDs, sparse directed adjacency, synapse lifecycle and deterministic delayed spike-event delivery. It does not own or step concrete neuron models.

PR #11 merged at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`. Post-merge Documentation CI `50539177281`, Rust CI `50539177331` and Repository Backup `50539177249` all passed on the exact main HEAD. Backup artifact `17330263047` restored to that commit; bundle verification, clean restore and restored documentation validation all passed.

## 2. Exact-head CI evidence

| Workflow | Run | Result |
|---|---|---|
| Documentation CI | [50538477269](https://github.com/seacanfly/NeuralCore/actions/runs/50538477269) | Ubuntu 24.04 and Windows 2025 success on implementation head |
| Rust CI | [50538477293](https://github.com/seacanfly/NeuralCore/actions/runs/50538477293) | Ubuntu 24.04 and Windows 2025 success on implementation head |

The exact implementation head was `8804c06915b742a89405b77ad5661efacdadd305`. Both runners checked out the exact PR head into fresh GitHub-hosted workspaces and completed formatting, all-target compilation, Clippy with warnings denied, tests, rustdoc, all-target build, CLI smoke, LIF demo/benchmark, sparse graph demo and sparse graph benchmark.

## 3. Fresh-checkout repeat

| Workflow | Run | Result |
|---|---|---|
| Documentation CI | [50538626314](https://github.com/seacanfly/NeuralCore/actions/runs/50538626314) | Ubuntu and Windows success |
| Rust CI | [50538626426](https://github.com/seacanfly/NeuralCore/actions/runs/50538626426) | Ubuntu and Windows success |

The repeat head was `e2d410b9d8de551718d330075d76f2d0cb991714`. GitHub compare against implementation head `8804c06915b742a89405b77ad5661efacdadd305` shows only three documentation files changed: `01_PROJECT_STATUS.md`, `PROJECT_LEDGER.md` and the M03 task brief. The Rust source, tests, examples, benchmarks, Cargo manifest/lockfile and CI workflow are unchanged. Both OS runners therefore repeated the same implementation source tree from a fresh checkout.

## 4. Test evidence

| Test group | Result per OS |
|---|---:|
| Library/domain unit tests | 35 passed, 0 failed |
| CLI integration tests | 3 passed, 0 failed |
| Neuron model/batch integration tests | 6 passed, 0 failed |
| Public API integration tests | 2 passed, 0 failed |
| Sparse graph integration tests | 12 passed, 0 failed |
| **Total** | **58 passed, 0 failed** |

Coverage includes:
- NeuronId and SynapseId slot reuse, generation increment, stale-handle rejection and generation-overflow slot retirement.
- Directed adjacency, one edge per ordered pair, independent reverse edges, allowed self-edges, degree queries and stable synapse updates.
- Finite non-negative weight validation, separate excitatory/inhibitory polarity and positive integer step delay.
- Exact n+d delivery timing, sequential drains, duplicate source-spike rejection and target/source/synapse/event deterministic ordering.
- Pending-event snapshots across synapse updates; cancellation records on synapse and neuron deletion.
- Transactional fan-out on event-ID and step-index overflow; invalid inputs leave graph state unchanged.
- 100 repeated identical graph sequences with identical event traces and final statistics.
- Integration with the accepted M02 LIF model: a step-end spike maps to the matching graph completed-step index and its delayed event is delivered at the frozen due step.

## 5. Demonstration and informational benchmark

The deterministic graph example ended with:

```text
summary neurons=4 synapses=4 pending_events=0 current_step=4
```

The graph benchmark ran five repetitions for each frozen fixture. Both OS targets scheduled and delivered exactly 5,750 events (1k neurons / 5k synapses) and 57,500 events (10k neurons / 50k synapses), with zero pending events after the final drain.

The observed medians, CPU models, throughput and process peak working set are recorded in `docs/benchmarks/M03-001-sparse-graph-reference-vectors.md`. Results are runner-dependent and informational only; no performance threshold or scale guarantee is claimed.

## 6. Independent AI Verifier review

AI Verifier performed a separate second-pass review against the frozen task, ADR and vectors, including:
- generation-safe identity lifecycle and no generation wrap;
- sparse adjacency invariants and edge uniqueness;
- synapse polarity/weight/delay semantics and pending-event snapshots;
- all-or-nothing fan-out scheduling and sequential drain transactionality;
- deterministic event ordering and deletion cancellation;
- model-agnostic graph boundary and M02 LIF step mapping;
- safe Rust, dependency discipline, CI coverage and scope boundaries.

The review found no blocking correctness, determinism, transactionality, cross-platform or scope issue. The final verifier result is recorded in PR #11 conversation review comment ID `7874573564`; the earlier review qualification was corrected in comment `7874546528`.

**AI Verifier: PASS.**

## 7. Acceptance criteria

- [x] Generation-safe neuron/synapse IDs; slot reuse; stale handles; generation overflow retires slots.
- [x] Sparse directed adjacency; one edge per ordered pair; reverse edges independent; self-edge behavior explicit.
- [x] Synapse weight, polarity, delay, update and queued-event snapshot semantics match ADR-015.
- [x] Spike delay is integer-step based; due events drain sequentially and in deterministic order.
- [x] Fan-out scheduling is transactional on event-ID and step-index overflow.
- [x] Removing synapses/nodes removes adjacency and cancels pending events with trace reasons.
- [x] Graph does not own or step concrete NeuronModel instances; M02 LIF integration test passes.
- [x] 100-run deterministic replay passes.
- [x] Demo and informational benchmark pass with exact frozen event counts.
- [x] Windows/Linux exact-head CI passes.
- [x] Windows/Linux fresh-checkout repeat passes on identical implementation source tree.
- [x] AI Verifier PASS; no unsafe code, third-party dependency or out-of-scope feature.

## 8. Decision and next dependency

M03-001 is **ACCEPTED and MERGED** in PR #11 at `f5537ed2581bad56cc1555b5d57c4946ad346d1c`. Post-merge Documentation CI `50539177281`, Rust CI `50539177331` and Repository Backup `50539177249` passed on the exact main HEAD. Backup artifact `17330263047` restored to the exact commit and the restored documentation validator passed.

M03 acceptance unlocks M04 sparse activation and M05 persistence work. Learning/plasticity, knowledge, memory, distributed scheduling and hot-swap remain downstream and out of scope for M03-001.
