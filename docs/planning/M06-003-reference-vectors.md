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
| HC-013 | One edge starts at 1.0 nA. STDP snapshot has pre_trace=1.0, post_trace=0.0, last_trace_step=9; tau_pre=tau_post=1; a_plus=a_minus=0.1; both endpoints spike at step 10. Hebbian eta=0.1, w_max=2.0. Homeostasis window closes at step 10 with target neuron count n=3/10. | STDP: 1.0→1.0367879441171441; Hebbian: 1.0367879441171441→1.1331091497054298; Homeostasis: 1.1331091497054298→1.0764536922201582 (factor 0.95). Three events in rule order; each before equals prior after.
| HC-014 | Multiple changed edges in one rule. | Events sorted by SynapseId; stable across replay. |
| HC-015 | Use a natural invalid later-rule precondition (Hebbian w_max below the overlaid STDP weight) after STDP proposal. | Graph, all engine state and log remain byte-identical. |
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
