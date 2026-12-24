# M06-003 HC Reference Vectors — Frozen Specification

Status: ACCEPTED / FROZEN by ADR-023 Planning Gate on 2026-12-24. Units: nA and spikes per processed step. Candidate f64 absolute tolerance: 1e-12 for analytic formula vectors.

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

HC-015 uses only a private test-only proposal seam to fail after STDP proposal preparation; HC-016 may use a private test-only graph commit seam. Neither creates a production failpoint or environment-controlled backdoor.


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


## Canonical test-name mapping (frozen with this proposal)

The following names are reserved as the one-to-one Rust integration/unit test mapping. Implementation must use these exact names or record an explicit, reviewed rename before the Implementation Gate; every HC vector must be exercised.

| Vector | Canonical Rust test name |
|---|---|
| HC-001 | `hc_001_rejects_invalid_homeostasis_and_log_configuration` |
| HC-002 | `hc_002_scales_zero_activity_population_to_1_10` |
| HC-003 | `hc_003_scales_one_spike_population_to_1_05` |
| HC-004 | `hc_004_preserves_target_rate_as_exact_noop` |
| HC-005 | `hc_005_scales_three_spike_population_to_0_95` |
| HC-006 | `hc_006_scales_maximum_activity_population_to_0_60` |
| HC-007 | `hc_007_clamps_homeostasis_weight_at_upper_bound` |
| HC-008 | `hc_008_scales_excitatory_but_not_inhibitory_incoming_edges` |
| HC-009 | `hc_009_defers_homeostasis_until_tenth_successful_call` |
| HC-010 | `hc_010_resets_window_counters_between_consecutive_windows` |
| HC-011 | `hc_011_rejects_empty_duplicate_and_stale_population_ids` |
| HC-012 | `hc_012_rejects_duplicate_stale_spikes_and_invalid_steps_atomically` |
| HC-013 | `hc_013_composes_stdp_hebbian_and_homeostasis_with_frozen_arithmetic` |
| HC-014 | `hc_014_orders_multiple_rule_events_by_synapse_id` |
| HC-015 | `hc_015_keeps_all_state_unchanged_when_hebbian_proposal_fails` |
| HC-016 | `hc_016_keeps_all_state_unchanged_when_final_graph_batch_fails` |
| HC-017 | `hc_017_evicts_oldest_events_and_tracks_drop_count` |
| HC-018 | `hc_018_preflights_sequence_and_drop_counter_overflow` |
| HC-019 | `hc_019_omits_zero_delta_and_clamp_noop_events` |
| HC-020 | `hc_020_retains_newest_capacity_events_when_append_batch_overflows` |
| HC-021 | `hc_021_restores_mid_window_and_matches_uninterrupted_execution` |
| HC-022 | `hc_022_migrates_schema_v2_to_v3_without_plasticity_state` |
| HC-023 | `hc_023_rejects_invalid_plasticity_snapshot_before_exposing_coordinator` |
| HC-024 | `hc_024_enforces_each_ablation_mode_without_inactive_rule_mutation` |
| HC-025 | `hc_025_keeps_weights_finite_bounded_over_ten_thousand_steps` |
| HC-026 | `hc_026_replays_identical_fixture_to_identical_digests` |
| HC-027 | `hc_027_restores_after_window_boundary_without_duplicate_update` |
| HC-028 | `hc_028_counts_population_without_incoming_excitatory_edges` |
| HC-029 | `hc_029_rejects_incompatible_combined_weight_bounds_before_binding` |
| HC-030 | `hc_030_rejects_nonconsecutive_steps_without_mutation` |
| HC-031 | `hc_031_rejects_population_id_reused_with_new_generation` |
| HC-032 | `hc_032_documents_zero_weight_edge_cannot_be_revived_by_scaling` |
| HC-033 | `hc_033_rejects_factor_bounds_that_exclude_neutral_factor_one` |
| HC-034 | `hc_034_starts_windows_from_first_successful_call_not_step_modulo` |
| HC-035 | `hc_035_preserves_v1_writer_and_v1_v2_v3_snapshot_migration` |
| HC-036 | `hc_036_preflights_all_variable_length_plasticity_arrays` |
| HC-037 | `hc_037_requires_exact_zero_to_wmax_combined_weight_interval` |
| HC-038 | `hc_038_omits_zero_delta_stdp_candidate_from_event_audit` |
| HC-039 | `hc_039_bounds_snapshot_encoding_at_payload_and_log_capacity_limits` |
