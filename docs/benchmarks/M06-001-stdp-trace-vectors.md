# M06-001 STDP Reference Vectors — STDP-001..022

- Version: 0.1.0.
- Status: FROZEN FOR IMPLEMENTATION; planning PR #62 merged as 104500b2188c30b5e1b4a10811fedecca4645ecc.
- Task: M06-001.
- ADR: docs/decisions/ADR-021-stdp-trace-semantics.md.
- Numeric comparison: absolute tolerance 1e-12 for f64 reference values.
- Time base: integer SimStep.

## 1. Frozen reference configuration

| Parameter | Value |
|---|---:|
| a_plus_na | 0.1 |
| a_minus_na | 0.12 |
| tau_pre_steps | 20 |
| tau_post_steps | 25 |
| initial weight | 1.0 nA |
| minimum weight | 0.0 nA |
| maximum weight | 2.0 nA |

## 2. Analytic reference values

For a single pre spike followed by a post spike after delta steps:

\[
\Delta w = 0.1\exp(-\Delta t/20)
\]

For a single post spike followed by a pre spike after delta steps:

\[
\Delta w = -0.12\exp(-\Delta t/25)
\]

| Delta steps | Causal potentiation delta | Final weight | Anti-causal depression delta | Final weight |
|---:|---:|---:|---:|---:|
| 1 | +0.09512294245007141 | 1.0951229424500715 | -0.11529473269827878 | 0.8847052673017213 |
| 2 | +0.09048374180359596 | 1.0904837418035960 | -0.11077396156639628 | 0.8892260384336037 |
| 5 | +0.07788007830714050 | 1.0778800783071405 | -0.09824769036935782 | 0.9017523096306421 |
| 10 | +0.06065306597126335 | 1.0606530659712634 | -0.08043840552427671 | 0.9195615944757233 |
| 20 | +0.036787944117144235 | 1.0367879441171441 | -0.05391947569406658 | 0.9460805243059334 |

## 3. Required vectors

| Vector | Input / condition | Expected result |
|---|---|---|
| STDP-001 | finite valid config | accepted; invalid/NaN/Infinity/negative amplitudes and non-positive taus rejected |
| STDP-002 | pre at step 1, post at step 1+Δt | positive delta matching analytic table |
| STDP-003 | post at step 1, pre at step 1+Δt | negative delta matching analytic table |
| STDP-004 | first pre and post both at same step | zero delta for that same-step pair; both traces increment |
| STDP-005 | pre trace advanced by Δt=1,2,5,10,20 | matches exp(-Δt/20) within 1e-12 |
| STDP-006 | post trace advanced by Δt=1,2,5,10,20 | matches exp(-Δt/25) within 1e-12 |
| STDP-007 | pre and post both at current step with nonzero prior traces | both contributions use prior decayed traces; current increments occur afterwards |
| STDP-008 | multiple touched synapses and unordered spike input | report and updates sorted by SynapseId; repeated execution identical |
| STDP-009 | candidate weight below min / above max / exactly at bounds | clamp to [0,2] without NaN/Infinity |
| STDP-010 | invalid weight, config, trace or computed delta | typed error; graph and engine state unchanged |
| STDP-011 | excitatory and inhibitory synapses | magnitude may change; polarity unchanged |
| STDP-012 | delay/endpoints/IDs/topology captured before process | all unchanged after successful STDP |
| STDP-013 | duplicate NeuronId in one step | reject before mutation |
| STDP-014 | duplicate or decreasing SimStep | reject before mutation |
| STDP-015 | disable after traces accumulated, process disabled steps, re-enable | traces cleared; no latent weight update |
| STDP-016 | batch contains one stale/invalid SynapseId after valid candidates | entire graph batch and engine trace commit fail atomically |
| STDP-017 | fixed graph + fixed spike sequence replayed twice | identical weight bits/report on same platform |
| STDP-018 | snapshot engine, restore into identical graph, continue same spikes | identical subsequent traces/weights/report |
| STDP-019 | snapshot contains deleted or reused-generation SynapseId | restore rejects stale ID |
| STDP-020 | empty spike set or no eligible synapse | no weight change; step bookkeeping remains valid |
| STDP-021 | SimStep overflow/extreme gap and tiny positive tau | finite decay to zero or typed error; never NaN |
| STDP-022 | long deterministic run with mixed pre/post spikes | fixed topology, finite traces, bounded weights, unchanged polarity/delay |

## 4. Transaction and state invariants

- Source graph topology and IDs are unchanged.
- A failed step changes neither graph weights nor engine trace state.
- Graph revision increments once if a successful batch changes one or more weights; empty or all-no-op batches do not advance the revision.
- The STDP snapshot is sorted by (synapse slot, generation), contains no duplicate ID and rejects unknown fields/versions.
- Already scheduled events retain the signed current captured at schedule time; updated weights apply only to future scheduling.
- Self-loop synapses are supported; first same-step event has zero delta and increments both traces.

## 5. Executable test mapping

| Vector | Executable test in tests/stdp.rs |
|---|---|
| STDP-001 | stdp_001_validates_finite_config_and_parameter_boundaries |
| STDP-002 | stdp_002_causal_pre_before_post_matches_analytic_reference |
| STDP-003 | stdp_003_anti_causal_post_before_pre_matches_analytic_reference |
| STDP-004 | stdp_004_same_step_zero_lag_pair_is_neutral; stdp_self_loop_same_step_spike_updates_both_traces_without_pair_delta |
| STDP-005 | stdp_005_pre_trace_decay_matches_all_frozen_time_deltas |
| STDP-006 | stdp_006_post_trace_decay_matches_all_frozen_time_deltas |
| STDP-007 | stdp_007_all_same_step_contributions_use_prior_decayed_traces |
| STDP-008 | stdp_008_multiple_synapses_are_reported_in_stable_id_order |
| STDP-009 | stdp_009_weights_clamp_at_both_configured_bounds |
| STDP-010 | stdp_001_validates_finite_config_and_parameter_boundaries; stdp_010_invalid_numeric_state_fails_without_mutation; stdp_010_computed_overflow_is_rejected_before_graph_or_trace_commit; stdp_snapshot_rejects_invalid_version_duplicate_and_nonfinite_trace |
| STDP-011 | stdp_011_polarity_and_delay_are_preserved_for_both_synapse_types; stdp_scheduler_keeps_already_queued_current_after_weight_update |
| STDP-012 | stdp_012_topology_and_generation_safe_synapse_ids_remain_unchanged; stdp_engine_rejects_a_different_graph_instance_with_matching_local_ids |
| STDP-013 | stdp_013_duplicate_neuron_spikes_are_rejected_before_mutation |
| STDP-014 | stdp_014_step_mismatch_and_repeated_processing_are_rejected (includes restored same-step repeat) |
| STDP-015 | stdp_015_disable_clears_traces_and_prevents_latent_learning |
| STDP-016 | stdp_016_failed_step_preserves_all_weights_and_engine_trace_state; atomic_weight_batch_validates_every_entry_before_mutation (src/graph/sparse.rs unit test) |
| STDP-017 | stdp_017_fixed_sequence_replay_is_bit_deterministic |
| STDP-018 | stdp_018_snapshot_restore_continuation_is_equivalent; stdp_snapshot_rejects_invalid_version_duplicate_and_nonfinite_trace (includes missing live-synapse entry); stdp_snapshot_after_reenable_before_next_enabled_step_restores_empty_trace_state |
| STDP-019 | stdp_019_restore_rejects_stale_deleted_synapse_trace_entries |
| STDP-020 | stdp_020_empty_spike_set_advances_trace_bookkeeping_without_weight_change (empty and unrelated-spike/no-eligible cases) |
| STDP-021 | stdp_021_tiny_tau_and_extreme_decay_remain_finite (including SimStep overflow boundary) |
| STDP-022 | stdp_022_long_run_keeps_weights_and_traces_bounded_and_topology_fixed |

