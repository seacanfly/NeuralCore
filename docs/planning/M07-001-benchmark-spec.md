# M07-001 Structural Plasticity — Proposed Benchmark and Stress Protocol

- Status: DRAFT / NOT FROZEN
- Task: M07-001
- Related proposal: ADR-024 (Proposed), M07-001 reference-vector inventory.

## 1. Goals

Measure deterministic bounded topology change, candidate-processing cost, pruning behavior, memory growth and false-connection control. This is not a hardware-independent throughput SLA.

## 2. Proposed workloads

- Sparse low-churn: mostly rejected candidates, a small stable set of confirmed edges.
- Sparse generation: submit a bounded candidate-pair stream over a large fixed population; instrument candidate visits and prove no O(V²) all-pairs enumeration or dense matrix allocation.
- Growth burst: many qualified candidates competing for global, per-node and regional budgets; cross-region edges consume one quota unit in each distinct endpoint region (same-region once).
- Prune/retain mix: low-value edges, rare-but-useful edges and protected edges evaluated over multiple windows.
- Pending-event churn: structural removals while the graph contains delayed events, proving cancellation remains bounded and deterministic.
- Snapshot continuation: capture/restore candidate windows and structural audit state, then compare subsequent topology and events.
- Snapshot resource boundary: exercise proposed caps of 1m candidates, 1m total evidence, 64 evidence/candidate, 1m structural events, 1m cooldown entries, 10m region entries, 100m retention entries and 4,096 batch operations under the existing 512 MiB payload limit; all arrays preflight before allocation.
- Negative control: high co-occurrence but no predictive value; require zero accepted edges on the labelled negative fixture (FPR=0 for that fixture), and report FP/(FP+TN) and FP/(TP+FP) with explicit denominators.
- Stress: at least 100,000 successful committed topology operations (growth + pruning combined) under fixed budgets; report candidate decisions, accepted/rejected proposals and committed operations separately. The 100,000 requirement applies to committed structural operations, not merely attempted candidates.

## 3. Determinism

Run the same canonical initial graph and evidence stream 20 times from fresh state. Compare topology hash, candidate outcomes, counters, structural events, pending-event state and final budget usage. Cross-platform runs must produce identical canonical digests. Hash serialization must use a frozen field order and stable integer encodings; no HashMap iteration order.

## 4. Measurements

Record OS, CPU, architecture, Rust/Cargo versions, fixture sizes, candidate count, accepted/rejected operations, growth/prune counts, false-connection rate, p50/p95 latency, throughput and peak RSS. Report maximum observed global, regional and per-neuron degree usage. All counters and digests must be emitted by the benchmark harness, not copied manually.

## 5. Additional review workloads

- Fixed-population budget boundary: validate global and per-region neuron ceilings, complete region mapping and stale mapping rejection without a dense graph scan.
- Topology policy: compare self-loop/cycle allowed and rejected modes; report visited-node/edge counts and enforce a deterministic cycle-search work cap.
- STDP trace reconciliation: prune and recreate a slot with a new generation, then run M06 and snapshot/restore; no stale trace may remain and unaffected traces must be identical.
- Continuation boundary: attempt structural commit with an outstanding activation continuation and verify typed retryable rejection with no mutation.
- Audit aggregation: report M06 potentiation/depression separately from M07 growth/prune events, proving no duplicate counts or log records.

- Batch cancellation complexity: compare batched removal against a fixture with many pending events and many removed synapses; assert one queue traversal, exact cancellation count/order, unchanged unrelated events and bounded report memory.
- Graph revision semantics: assert exactly one mutation-revision increment for a successful multi-edge batch and zero for every rejected batch.
- STDP restore boundary: snapshot after edge prune/growth and restore enabled/disabled STDP coordinator states; compare exact trace IDs and replay digests.

- Graph-instance binding: replay a candidate state against a different graph with coincident slot/generation IDs and verify rejection; restore the snapshot against its restored graph and verify deterministic continuation.
- Immediate post-growth persistence: after adding an edge with initialized STDP, encode/decode before another STDP call; compare exact trace IDs, zero trace values, last_processed_step and subsequent replay digest.
- Audit trace completeness: emit and hash policy version, evidence source/episode IDs, graph revision, event sequence, step, affected IDs, reason codes and cancellation counts; verify export is bounded and deterministic.
## 6. Threshold policy

Hard correctness gates: budgets never exceeded, no duplicate/dangling/stale ID, atomic rollback, bounded candidate/evidence/audit/snapshot payloads and deterministic digest equality. Throughput and peak RSS remain informational until representative target hardware and scale goals are declared. Exact workload sizes and tolerances are not yet frozen.
