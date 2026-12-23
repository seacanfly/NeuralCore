# M06-003 HC Reference Vectors — Proposal

Status: PROPOSED / UNFROZEN until ADR-023 Planning Gate acceptance. Units: nA and spikes per processed step. Candidate f64 absolute tolerance: 1e-12 for analytic formula vectors.

Constants: W=10, target=0.2, eta=0.5, factor clamp [0.5,1.5], weight clamp [0,2.0] nA. Formula: r=n/W; f=clamp(1+eta(target-r),0.5,1.5); w'=clamp(f*w,0,2).

| ID | Setup | Expected |
|---|---|---|
| HC-001 | NaN/infinite target/gain/factor/weight bounds; target outside [0,1]; gain outside (0,1]; factor bounds with min<=0 or min>max; weight bounds with min<0 or min>=max; log capacity outside 1..=1,000,000. Window is a fixed 10-step constant, not a config field. | Config rejected; no mutation. |
| HC-002 | W=10, n=0, w=1.0. | r=0, f=1.10, w'=1.10. |
| HC-003 | W=10, n=1, w=1.0. | r=0.1, f=1.05, w'=1.05. |
| HC-004 | W=10, n=2, w=1.0. | r=0.2, f=1.00, w'=1.00; no event. |
| HC-005 | W=10, n=3, w=1.0. | r=0.3, f=0.95, w'=0.95. |
| HC-006 | W=10, n=10, w=1.0. | r=1.0, f=0.60, w'=0.60. |
| HC-007 | W=10, n=0, w=1.95. | Raw 2.145; w'=2.0 upper clamp. |
| HC-008 | One excitatory and one inhibitory incoming edge; n=0. | Excitatory scales 1.10; inhibitory bit-identical. |
| HC-009 | Process 9 of 10 window steps with n=0. | No update before step 10; tenth step includes its spikes then closes window. |
| HC-010 | Consecutive windows with n=0 then n=2. | Factors 1.10 then 1.00; counters reset exactly at boundary. |
| HC-011 | Empty, duplicate or stale-generation population ID. | Construction rejects; graph unchanged. |
| HC-012 | Duplicate/stale spike, graph mismatch, wrong/non-increasing step. | Reject before mutation; counters and last step unchanged. |
| HC-013 | Graph current step=10; restore coordinator last_processed_step=9 with a 10-step window that started at step 1, processed_steps=9 and target count=2. STDP snapshot has pre_trace=1.0, post_trace=0.0, last_trace_step=9; tau_pre=tau_post=1; a_plus=a_minus=0.1. At step 10 both endpoints spike. Hebbian eta=0.1, w_max=2.0. The target count becomes 3/10 and closes the window. | STDP: 1.0→1.0367879441171441; Hebbian: 1.0367879441171441→1.1331091497054298; Homeostasis: 1.1331091497054298→1.0764536922201582 (factor 0.95). Three events in rule order; each before equals prior after.
| HC-014 | Multiple changed edges in one rule. | Events sorted by SynapseId; stable across replay. |
| HC-015 | Private unit-test-only seam returns a typed error from the Hebbian proposal after a valid STDP proposal has been prepared; no production failpoint/API is exposed. | Graph, all engine state and log remain byte-identical; no rollback write occurs. |
| HC-016 | Inject final atomic graph-batch validation failure. | Same no-mutation invariant; no rollback write. |
| HC-017 | Capacity 3; append five events to empty log. | Retain sequence [3,4,5], dropped=2, next=6. |
| HC-018 | Sequence or dropped counter append would overflow u64. | Preflight rejects before graph/engine commit. |
| HC-019 | Zero delta or clamp no-op. | No event. |
| HC-020 | Append batch exceeds capacity. | Retain newest capacity events; dropped includes all discarded. |
| HC-021 | Snapshot after 4/10 window steps; restore and process same remaining six. | Events, counters, weights, next sequence equal uninterrupted run. |
| HC-022 | Decode v2 and migrate to v3. | Plasticity=None; graph/LIF/generation unchanged; old v1/v2 golden bytes unchanged. |
| HC-023 | Invalid plasticity DTO: stale IDs, unsorted/duplicate IDs, bad traces, wrong step, invalid ring counters/version. | Typed restore rejection; no partial coordinator exposed. |
| HC-024 | StdpOnly, HebbianOnly, HomeostasisOnly, Combined on equivalent fresh fixtures. | Only selected rules mutate weights/state/log; each matches its reference digest. |
| HC-025 | 10,000 steps with alternating low/high windows. | All weights finite/in [0,2]; counters <=10; log <=capacity; dropped exact. |
| HC-026 | Replay same fixture 100 times. | Identical event sequence, final weight/topology digests and snapshot bytes. |
| HC-027 | Restore immediately after a completed window boundary. | Next window starts at zero counters; no duplicate/skipped update. |
| HC-028 | Population member has no incoming excitatory edges. | Activity counted/snapshotted; no event or topology change. |
| HC-029 | Combined mode uses mismatched STDP/Hebbian/Homeostasis weight bounds or graph contains an initial weight outside the shared interval. | Coordinator construction rejects before binding; graph remains unchanged. |
| HC-030 | After first step, submit a skipped or non-consecutive SimStep (including overflow after u64::MAX). | Reject before mutation; no window count, trace, last-step or log change.

Every HC ID must map to a named Rust test and the verification guide. HC-015 uses a naturally invalid later-rule precondition (e.g. Hebbian w_max below the overlaid STDP weight) to prove proposals do not partially commit. HC-016 may use an internal test-only graph commit seam; no production failpoint/environment backdoor.


| HC-031 | Construct with a live population ID, then remove that neuron and reuse its allocator slot with a new generation before the next process call. | The next call rejects the stale population ID before any graph, engine, counter or log mutation. |
| HC-032 | A population member has one or more incoming excitatory edges whose weights are all exactly zero and its activity is below target. | Counters update; all weights remain zero; no event is emitted. This documents the multiplicative-scaling limitation. |
| HC-033 | Factor bounds are finite and ordered but lie wholly above 1 or wholly below 1 (e.g. [1.1,1.5] or [0.5,0.9]). | Config rejected; the target-rate no-op invariant cannot be violated. |
| HC-034 | Start a fresh coordinator when graph.current_step is an arbitrary value (including 0 and a non-multiple of 10); process exactly ten consecutive calls. | First call begins the window; calls 1..9 do not apply homeostasis; call 10 applies it once and resets counters. Windowing is by successful calls, not SimStep modulo. |
| HC-035 | Verify legacy encode() remains schema v1 byte-compatible; encode_current() writes v3 with plasticity=None; migrate a frozen v2 fixture to v3 and a frozen v1 fixture through v2 to v3. | v1/v2 historical fixture bytes remain unchanged; migration report lists v1→v2→v3; graph/LIF/generation remain identical and plasticity is None. |
| HC-036 | Decode v3 payloads with oversized population, STDP trace, window-counter or event arrays. | Streaming preflight rejects before typed DTO vectors are materialized; payload and graph ceilings remain enforced. |
| HC-037 | Attempt Combined construction with STDP w_min>0, differing STDP/Hebbian/Homeostasis maxima, or Homeostasis w_min>0. | Reject before graph binding; the only compatible common interval is [0,w_max]. |
| HC-038 | STDP produces a zero-delta candidate for an incident synapse; a later rule may or may not change it. | No zero-delta event is appended; event before/after values chain from the previous overlay value. |
| HC-039 | Configure the maximum permitted event-log capacity and encode a full valid plasticity snapshot near the payload ceiling. | Snapshot encoding either succeeds within the 512 MiB hard payload ceiling or fails with a typed resource-limit error before unbounded allocation; no partial snapshot is returned. |

Every HC ID must map to a named Rust test and the verification guide. HC-015 uses only a private test-only proposal seam; HC-016 may use a private test-only graph commit seam. Neither creates a production failpoint or environment-controlled backdoor.
