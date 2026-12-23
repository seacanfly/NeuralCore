# M06-002 Hebbian Reference Vectors — HB-001..015

- Version: 1.0.0 (FROZEN).
- Status: FROZEN by M06-002 Planning Gate; changes require a versioned spec change proposal and verifier review.
- Task: M06-002.
- ADR candidate: docs/decisions/ADR-022-hebbian-association-semantics.md.
- Time base: discrete SimStep; activity is binary.
- Numeric comparison candidate: absolute tolerance 1e-12 for analytic values.

## 1. Candidate reference configuration

| Parameter | Candidate value |
|---|---:|
| Dimensionless learning rate eta | 0.25 |
| Per-synapse minimum | 0.0 nA (implicit) |
| Per-synapse maximum | 1.0 nA |
| Activity encoding | binary spike / no spike |
| Eligible polarity | excitatory only |
| Normalization | binary Oja-style postsynaptic normalization per incoming edge |

These values are frozen reference-fixture values, not mandatory production defaults. The candidate rule uses a dimensionless learning rate eta and binary Oja-style activity.

## 2. Candidate analytic examples

### 2.1 Repeated co-activity and soft saturation

For one directed excitatory edge with initial normalized weight \(u_0=0.5\), \(\eta=0.25\) and \(w_{\max}=1.0\) nA, each same-step source/target co-activity applies:

\[
u_{n+1}=u_n+0.25(1-u_n),\qquad
u_n=1-(1-u_0)(0.75)^n
\]

| Co-active target steps | Expected weight (nA) |
|---:|---:|
| 0 | 0.5 |
| 1 | 0.625 |
| 2 | 0.71875 |
| 3 | 0.7890625 |
| 4 | 0.841796875 |
| 5 | 0.88134765625 |

The weight approaches \(w_{\max}\) without exceeding it. Source-only activity does not update the edge.

### 2.2 Postsynaptic-only normalization

For two incoming excitatory edges to one target:
- edge A: 0.8 nA; its source spikes with the target;
- edge B: 0.6 nA; its source does not spike;
- \(w_{\max}=1.0\) nA;
- \(\eta=0.25\).

Candidate Oja-style updates:
- A: \(0.8+0.25(1.0-0.8)=0.85\) nA;
- B: \(0.6-0.25(0.6)=0.45\) nA.

A co-active input strengthens while an inactive input to the active target weakens. The rule does not impose a total incoming L1 budget; it normalizes each eligible weight independently.


## 3. Required vectors

| Vector | Input / condition | Expected result |
|---|---|---|
| HB-001 | finite valid config and numeric boundaries | valid config accepted; NaN/Infinity, eta outside (0,1], and invalid maximum rejected |
| HB-002 | source and target of an excitatory directed edge spike in same step | positive bounded update; report reason CoActivityPotentiation and one potentiated count |
| HB-003 | source-only, target-only, unrelated or empty spike set | source-only/unrelated/empty: no update; target-only: incoming excitatory weights decay by (1-eta), reason PostOnlyDepression |
| HB-004 | one directed edge exists; then add a reciprocal edge and repeat same-step co-activity | only existing directed edges are updated; when reciprocal edges both exist and both endpoints spike, each direction independently qualifies; no edge is created |
| HB-005 | repeated co-activity from 0.5 nA with eta 0.25 and max 1.0 | 0.625, 0.71875, 0.7890625, 0.841796875, 0.88134765625 |
| HB-006 | two incoming edges 0.8 and 0.6; first source and target spike, second source does not; eta 0.25; max 1.0 | final weights 0.85 and 0.45; one CoActivityPotentiation and one PostOnlyDepression record; report counts are 1/1 |
| HB-007 | weight at 0/max, invalid out-of-bound existing state | zero/max boundaries preserved; invalid initial state rejected without mutation |
| HB-008 | non-finite/out-of-range existing weight or invalid/stale synapse | typed failure; all graph and rule state unchanged |
| HB-009 | excitatory, inhibitory and self-loop synapses; topology snapshot before/after | excitatory eligible; inhibitory unchanged; a spiking self-loop strengthens; IDs/endpoints/polarity/delay/topology unchanged |
| HB-010 | duplicate neuron IDs, wrong graph step, repeated/decreasing step | reject before mutation |
| HB-011 | enabled -> disabled -> disabled steps -> re-enabled | no updates while disabled and no deferred activity |
| HB-012 | same graph and fixed spike sequence replayed twice | identical same-platform weight bits and report digest |
| HB-013 | memoryless state contract | no per-synapse snapshot DTO; verify graph identity and strictly increasing step bookkeeping; explicitly N/A for trace restore |
| HB-014 | Hebbian-only, STDP-only, no-learning controls | Hebbian changes only its eligible co-active excitatory edges; STDP follows its own timing vectors; no-learning control unchanged |
| HB-015 | at least 10,000 fixed-seed updates across repeated and sparse co-activity | finite bounded weights, per-synapse bounds maintained, topology fixed and deterministic |

## 4. Transaction and invariants

- All target and synapse IDs are validated before mutation.
- All candidate values must remain finite.
- A failed update leaves every graph weight and rule bookkeeping unchanged.
- Only weight magnitude may change; graph topology, IDs, endpoints, polarity and delay remain unchanged.
- Inhibitory synapses are not modified by this initial excitatory association rule.
- A successful no-op does not advance graph mutation revision.
- Already scheduled events retain signed current captured at schedule time.
- Reports and updates use stable ID ordering; only changed weights are included, and each update carries CoActivityPotentiation or PostOnlyDepression reason.
- Existing non-finite or out-of-range incoming excitatory weights are rejected before any mutation.

## 5. Executable test mapping (planned)

| Vector | Planned executable test |
|---|---|
| HB-001 | hebbian_001_validates_config_and_numeric_boundaries |
| HB-002 | hebbian_002_same_step_directed_coactivity_increases_weight |
| HB-003 | hebbian_003_source_only_and_unrelated_activity_do_not_update_target_only_depresses |
| HB-004 | hebbian_004_only_existing_directed_edges_are_updated |
| HB-005 | hebbian_005_repeated_association_saturates_at_weight_max |
| HB-006 | hebbian_006_oja_post_only_normalization_matches_reference |
| HB-007 | hebbian_007_weight_bounds_and_invalid_initial_state_are_enforced |
| HB-008 | hebbian_008_invalid_numeric_and_graph_errors_are_transactional |
| HB-009 | hebbian_009_topology_polarity_delay_and_ids_are_unchanged |
| HB-010 | hebbian_010_duplicate_and_invalid_steps_are_rejected |
| HB-011 | hebbian_011_disable_and_reenable_have_no_latent_activity |
| HB-012 | hebbian_012_fixed_sequence_replay_is_deterministic |
| HB-013 | hebbian_013_memoryless_state_and_graph_binding_contract |
| HB-014 | hebbian_014_rule_ablation_controls_are_independent |
| HB-015 | hebbian_015_long_run_is_bounded_and_deterministic |

## 6. Freeze requirements

Before implementation, Planning Gate must resolve:
1. Whether binary Oja-style per-edge normalization is retained or replaced by a simpler soft-bound rule.
2. Whether excitatory-only eligibility is the correct initial scope.
3. Exact behavior for invalid pre-existing incoming sums.
4. Whether the rule needs any snapshot state beyond last processed step and graph identity.
5. Exact report semantics and whether normalization-induced decreases are separately identified.
6. Exact numeric tolerance and benchmark fixture hashes.
