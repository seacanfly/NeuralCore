use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use neuralcore::{
    ActivationBudget, ActivationCandidate, ActivationDecision, ActivationEngine, ActivationOutcome,
    ActivationPolicy, ActivationQualityMetrics, AllowAllGate, GateDecision, InputGate, NeuronId,
    RegionId, SparseGraph, SynapsePolarity, ThresholdInhibitionPolicy, TopKPerRegionPolicy,
};

fn new_graph() -> SparseGraph {
    SparseGraph::new()
}

fn node(graph: &mut SparseGraph) -> NeuronId {
    graph.add_neuron().expect("add neuron")
}

fn budget() -> ActivationBudget {
    ActivationBudget {
        max_depth: 16,
        max_events_per_step: 100,
        max_total_activations: 100,
        max_activations_per_region: 100,
        max_step_advances_per_call: 100,
    }
}

fn completed(outcome: ActivationOutcome) -> neuralcore::ActivationReport {
    match outcome {
        ActivationOutcome::Completed(report) => *report,
        ActivationOutcome::Suspended { .. } => panic!("episode should complete"),
    }
}

#[derive(Clone, Copy)]
struct RejectOne {
    rejected: NeuronId,
}

impl InputGate for RejectOne {
    fn fingerprint(&self) -> String {
        format!("reject-one:v1:{:?}", self.rejected)
    }

    fn evaluate(&self, candidate: &neuralcore::ActivationCandidate) -> GateDecision {
        if candidate.neuron_id == self.rejected {
            GateDecision::Reject {
                reason_code: "fixture_rejected".to_owned(),
            }
        } else {
            GateDecision::Accept
        }
    }
}

#[test]
fn active_frontier_propagates_and_records_auditable_paths() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let b = node(&mut graph);
    let c = node(&mut graph);
    let d = node(&mut graph);
    graph
        .add_synapse(seed, b, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    graph
        .add_synapse(seed, c, SynapsePolarity::Excitatory, 0.25, 1)
        .unwrap();
    let b_to_d = graph
        .add_synapse(b, d, SynapsePolarity::Excitatory, 0.75, 1)
        .unwrap();
    let c_to_d = graph
        .add_synapse(c, d, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();

    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(8),
            &AllowAllGate,
            budget(),
        )
        .unwrap(),
    );

    assert_eq!(report.activated_ids, vec![seed, b, c, d]);
    assert_eq!(report.stats.visited_active_nodes, 4);
    assert_eq!(report.stats.processed_edges, 4);
    assert_eq!(report.stats.processed_events, 4);
    assert_eq!(report.stats.full_graph_scan_count, 0);
    let d_trace = report
        .trace
        .iter()
        .find(|entry| entry.neuron_id == d && entry.decision == ActivationDecision::Activated)
        .unwrap();
    assert_eq!(d_trace.depth, 2);
    assert_eq!(d_trace.score_na, Some(1.25));
    assert_eq!(d_trace.primary_path, vec![seed, b, d]);
    assert_eq!(d_trace.event_ids, vec![3, 4]);
    assert_eq!(d_trace.sources, vec![b, c]);
    assert_eq!(d_trace.synapse_ids, vec![b_to_d, c_to_d]);
    assert_eq!(graph.stats().pending_event_count, 0);
}

#[test]
fn activation_preserves_graph_topology_and_synapse_identity() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let first = node(&mut graph);
    let second = node(&mut graph);
    let isolated = node(&mut graph);
    let first_edge = graph
        .add_synapse(seed, first, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    let second_edge = graph
        .add_synapse(first, second, SynapsePolarity::Excitatory, 0.25, 1)
        .unwrap();

    let before = graph.stats();
    let before_adjacency = [
        (seed, graph.outgoing_synapses(seed).unwrap()),
        (first, graph.outgoing_synapses(first).unwrap()),
        (second, graph.outgoing_synapses(second).unwrap()),
        (isolated, graph.outgoing_synapses(isolated).unwrap()),
    ];

    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(8),
            &AllowAllGate,
            budget(),
        )
        .unwrap(),
    );

    let after = graph.stats();
    assert_eq!(after.neuron_count, before.neuron_count);
    assert_eq!(after.synapse_count, before.synapse_count);
    assert_eq!(graph.synapse(first_edge).unwrap().id, first_edge);
    assert_eq!(graph.synapse(second_edge).unwrap().id, second_edge);
    for (source, expected) in before_adjacency {
        assert_eq!(graph.outgoing_synapses(source).unwrap(), expected);
    }
    assert_eq!(report.activated_ids, vec![seed, first, second]);
    assert_eq!(after.pending_event_count, 0);
    assert!(graph.current_step().value() > 0);
}

#[test]
fn top_k_uses_score_then_neuron_id_and_seed_counts_in_global_budget() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let b = node(&mut graph); // slot 1 wins the equal-score tie
    let c = node(&mut graph); // slot 2 loses the equal-score tie
    let a = node(&mut graph);
    let d = node(&mut graph);
    graph
        .add_synapse(seed, a, SynapsePolarity::Excitatory, 0.9, 1)
        .unwrap();
    graph
        .add_synapse(seed, b, SynapsePolarity::Excitatory, 0.7, 1)
        .unwrap();
    graph
        .add_synapse(seed, c, SynapsePolarity::Excitatory, 0.7, 1)
        .unwrap();
    graph
        .add_synapse(seed, d, SynapsePolarity::Excitatory, 0.2, 1)
        .unwrap();

    let mut limits = budget();
    limits.max_total_activations = 3; // one seed + two selected candidates
    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(2),
            &AllowAllGate,
            limits,
        )
        .unwrap(),
    );

    assert_eq!(report.stats.activated, 3);
    assert_eq!(report.activated_ids, vec![seed, b, a]);
    assert!(
        report
            .trace
            .iter()
            .any(|entry| entry.neuron_id == a && entry.decision == ActivationDecision::Activated)
    );
    assert!(
        report
            .trace
            .iter()
            .any(|entry| entry.neuron_id == b && entry.decision == ActivationDecision::Activated)
    );
    let c_trace = report
        .trace
        .iter()
        .find(|entry| entry.neuron_id == c)
        .expect("C trace");
    assert_eq!(c_trace.decision, ActivationDecision::PolicyRejected);
    assert_eq!(c_trace.reason_code, "policy_rejected");
    let d_trace = report
        .trace
        .iter()
        .find(|entry| entry.neuron_id == d)
        .expect("D trace");
    assert_eq!(d_trace.decision, ActivationDecision::PolicyRejected);
    assert_eq!(d_trace.reason_code, "policy_rejected");
}

#[test]
fn signed_inhibition_and_strict_threshold_match_reference_vectors() {
    fn run_with_threshold(threshold: f64) -> (ActivationDecision, ActivationDecision) {
        let mut graph = new_graph();
        let excitatory = node(&mut graph);
        let inhibitory = node(&mut graph);
        let x = node(&mut graph);
        let y = node(&mut graph);
        graph
            .add_synapse(excitatory, x, SynapsePolarity::Excitatory, 0.6, 1)
            .unwrap();
        graph
            .add_synapse(inhibitory, x, SynapsePolarity::Inhibitory, 0.8, 1)
            .unwrap();
        graph
            .add_synapse(excitatory, y, SynapsePolarity::Excitatory, 0.6, 1)
            .unwrap();
        graph
            .add_synapse(inhibitory, y, SynapsePolarity::Inhibitory, 0.1, 1)
            .unwrap();

        let report = completed(
            ActivationEngine::run(
                &mut graph,
                &[excitatory, inhibitory],
                &Arc::new(BTreeMap::new()),
                &ThresholdInhibitionPolicy::new(threshold).unwrap(),
                &AllowAllGate,
                budget(),
            )
            .unwrap(),
        );
        let decision = |id| {
            report
                .trace
                .iter()
                .find(|entry| entry.neuron_id == id && entry.depth == 1)
                .unwrap()
                .decision
        };
        (decision(x), decision(y))
    }

    assert_eq!(
        run_with_threshold(0.25),
        (
            ActivationDecision::InhibitedNonPositive,
            ActivationDecision::Activated
        )
    );
    assert_eq!(
        run_with_threshold(0.50),
        (
            ActivationDecision::InhibitedNonPositive,
            ActivationDecision::InhibitedThreshold
        )
    );
}

#[test]
fn input_gate_rejection_is_traced_with_stable_reason() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let allowed = node(&mut graph);
    let rejected = node(&mut graph);
    graph
        .add_synapse(seed, allowed, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    graph
        .add_synapse(seed, rejected, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();

    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(8),
            &RejectOne { rejected },
            budget(),
        )
        .unwrap(),
    );

    let trace = report
        .trace
        .iter()
        .find(|entry| entry.neuron_id == rejected)
        .unwrap();
    assert_eq!(trace.decision, ActivationDecision::GateRejected);
    assert_eq!(trace.reason_code, "fixture_rejected");
    assert!(report.activated_ids.contains(&allowed));
    assert!(!report.activated_ids.contains(&rejected));
    assert_eq!(report.stats.gate_rejected, 1);
}

#[test]
fn duplicate_seeds_and_non_quiescent_graph_are_rejected_before_mutation() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();

    let duplicate = ActivationEngine::run(
        &mut graph,
        &[seed, seed],
        &Arc::new(BTreeMap::new()),
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget(),
    );
    assert!(duplicate.is_err());
    assert_eq!(graph.current_step().value(), 0);
    assert_eq!(graph.stats().pending_event_count, 0);
    assert_eq!(graph.query_neuron(seed).unwrap().last_spike_step, None);

    graph.schedule_spike(seed, graph.current_step()).unwrap();
    let pending = graph.stats().pending_event_count;
    let rejected = ActivationEngine::run(
        &mut graph,
        &[target],
        &Arc::new(BTreeMap::new()),
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget(),
    );
    assert!(rejected.is_err());
    assert_eq!(graph.stats().pending_event_count, pending);
    assert_eq!(graph.current_step().value(), 0);
}

#[test]
fn per_step_event_budget_traces_discarded_due_events() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let first = node(&mut graph);
    let second = node(&mut graph);
    graph
        .add_synapse(seed, first, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    graph
        .add_synapse(seed, second, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();

    let mut limits = budget();
    limits.max_events_per_step = 1;
    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(8),
            &AllowAllGate,
            limits,
        )
        .unwrap(),
    );

    assert_eq!(report.stats.processed_events, 1);
    assert_eq!(report.stats.budget_truncated, 1);
    assert!(
        report.trace.iter().any(|entry| entry.neuron_id == second
            && entry.decision == ActivationDecision::BudgetTruncated)
    );
}

#[test]
fn depth_limit_and_region_budget_are_enforced() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let first = node(&mut graph);
    let second = node(&mut graph);
    graph
        .add_synapse(seed, first, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    graph
        .add_synapse(first, second, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();

    let mut limits = budget();
    limits.max_depth = 1;
    limits.max_activations_per_region = 2; // seed + first
    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(8),
            &AllowAllGate,
            limits,
        )
        .unwrap(),
    );
    assert!(
        report
            .trace
            .iter()
            .any(|entry| entry.neuron_id == second
                && entry.decision == ActivationDecision::DepthLimit)
    );
    assert_eq!(report.stats.activated, 2);
}

#[test]
fn continuation_resume_matches_uninterrupted_episode() {
    fn make_graph() -> (SparseGraph, NeuronId, NeuronId) {
        let mut graph = new_graph();
        let seed = node(&mut graph);
        let target = node(&mut graph);
        graph
            .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.75, 3)
            .unwrap();
        (graph, seed, target)
    }

    let regions = Arc::new(BTreeMap::new());
    let (mut uninterrupted_graph, seed, _) = make_graph();
    let uninterrupted = completed(
        ActivationEngine::run(
            &mut uninterrupted_graph,
            &[seed],
            &regions,
            &TopKPerRegionPolicy::new(4),
            &AllowAllGate,
            budget(),
        )
        .unwrap(),
    );

    let (mut resumed_graph, resumed_seed, _) = make_graph();
    let mut first_call_budget = budget();
    first_call_budget.max_step_advances_per_call = 1;
    let (partial, continuation) = match ActivationEngine::run(
        &mut resumed_graph,
        &[resumed_seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        first_call_budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended {
            report,
            continuation,
        } => (*report, *continuation),
        ActivationOutcome::Completed(_) => panic!("expected suspension"),
    };
    assert_eq!(partial.stats.step_advances, 1);
    assert_eq!(resumed_graph.stats().pending_event_count, 1);

    let resumed = completed(
        ActivationEngine::resume(
            &mut resumed_graph,
            continuation,
            &Arc::clone(&regions),
            &TopKPerRegionPolicy::new(4),
            &AllowAllGate,
            budget(),
        )
        .unwrap(),
    );
    assert_eq!(resumed, uninterrupted);
    assert_eq!(
        resumed_graph.current_step(),
        uninterrupted_graph.current_step()
    );
    assert_eq!(resumed_graph.stats().pending_event_count, 0);
}

#[test]
fn one_hundred_fresh_runs_have_identical_activation_reports() {
    fn once() -> neuralcore::ActivationReport {
        let mut graph = new_graph();
        let a = node(&mut graph);
        let b = node(&mut graph);
        let c = node(&mut graph);
        let d = node(&mut graph);
        graph
            .add_synapse(a, b, SynapsePolarity::Excitatory, 0.5, 2)
            .unwrap();
        graph
            .add_synapse(a, c, SynapsePolarity::Excitatory, 0.25, 1)
            .unwrap();
        graph
            .add_synapse(c, d, SynapsePolarity::Excitatory, 0.5, 2)
            .unwrap();
        graph
            .add_synapse(b, d, SynapsePolarity::Excitatory, 0.75, 1)
            .unwrap();
        completed(
            ActivationEngine::run(
                &mut graph,
                &[a],
                &Arc::new(BTreeMap::new()),
                &TopKPerRegionPolicy::new(8),
                &AllowAllGate,
                budget(),
            )
            .unwrap(),
        )
    }
    let expected = once();
    for _ in 0..100 {
        assert_eq!(once(), expected);
    }
}

#[test]
fn quality_metrics_report_recall_and_false_activation_rate() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let relevant = node(&mut graph);
    let irrelevant = node(&mut graph);
    graph
        .add_synapse(seed, relevant, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    // The irrelevant node is intentionally isolated and must not be visited.

    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(8),
            &AllowAllGate,
            budget(),
        )
        .unwrap(),
    );
    let expected: BTreeSet<_> = [relevant].into_iter().collect();
    let metrics = ActivationQualityMetrics::calculate(&report, &expected, 1);
    assert_eq!(metrics.relevant_activated, 1);
    assert_eq!(metrics.false_activations, 0);
    assert_eq!(metrics.recall_at_k, Some(1.0));
    assert_eq!(metrics.false_activation_rate, Some(0.0));
    assert!(!report.activated_ids.contains(&irrelevant));
    assert_eq!(report.stats.full_graph_scan_count, 0);
}

#[test]
fn zero_step_budget_suspends_and_resume_with_wrong_graph_is_rejected() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.5, 2)
        .unwrap();

    let regions = Arc::new(BTreeMap::new());
    let mut limits = budget();
    limits.max_step_advances_per_call = 0;
    let continuation = match ActivationEngine::run(
        &mut graph,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        limits,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => *continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspension"),
    };

    let mut other_graph = new_graph();
    node(&mut other_graph);
    let error = ActivationEngine::resume(
        &mut other_graph,
        continuation,
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget(),
    )
    .unwrap_err();
    assert_eq!(
        error.kind,
        neuralcore::ActivationErrorKind::ContinuationGraphMismatch
    );
}

#[test]
fn per_region_budget_limits_each_region_independently() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let first = node(&mut graph);
    let second = node(&mut graph);
    graph
        .add_synapse(seed, first, SynapsePolarity::Excitatory, 0.9, 1)
        .unwrap();
    graph
        .add_synapse(seed, second, SynapsePolarity::Excitatory, 0.8, 1)
        .unwrap();

    let regions = Arc::new(
        [(first, RegionId::new(7)), (second, RegionId::new(7))]
            .into_iter()
            .collect(),
    );
    let mut limits = budget();
    limits.max_activations_per_region = 1;
    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &regions,
            &TopKPerRegionPolicy::new(8),
            &AllowAllGate,
            limits,
        )
        .unwrap(),
    );

    assert_eq!(report.activated_ids, vec![seed, first]);
    let truncated = report
        .trace
        .iter()
        .find(|entry| entry.neuron_id == second)
        .unwrap();
    assert_eq!(truncated.decision, ActivationDecision::BudgetTruncated);
    assert_eq!(truncated.reason_code, "activation_budget");
}

#[test]
fn global_activation_budget_includes_seed_and_traces_excess_candidate() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let first = node(&mut graph);
    let second = node(&mut graph);
    graph
        .add_synapse(seed, first, SynapsePolarity::Excitatory, 0.9, 1)
        .unwrap();
    graph
        .add_synapse(seed, second, SynapsePolarity::Excitatory, 0.8, 1)
        .unwrap();

    let mut limits = budget();
    limits.max_total_activations = 2; // one seed plus one event-reached candidate
    let report = completed(
        ActivationEngine::run(
            &mut graph,
            &[seed],
            &Arc::new(BTreeMap::new()),
            &TopKPerRegionPolicy::new(8),
            &AllowAllGate,
            limits,
        )
        .unwrap(),
    );

    assert_eq!(report.stats.activated, 2);
    assert_eq!(report.activated_ids, vec![seed, first]);
    let truncated = report
        .trace
        .iter()
        .find(|entry| entry.neuron_id == second)
        .unwrap();
    assert_eq!(truncated.decision, ActivationDecision::BudgetTruncated);
    assert_eq!(truncated.reason_code, "activation_budget");
}

struct DuplicateSelectionPolicy;

impl ActivationPolicy for DuplicateSelectionPolicy {
    fn fingerprint(&self) -> String {
        "duplicate-selection:v1".to_owned()
    }

    fn select(&self, candidates: &[ActivationCandidate]) -> Result<Vec<NeuronId>, String> {
        let candidate = candidates
            .first()
            .ok_or_else(|| "fixture expected one candidate".to_owned())?;
        Ok(vec![candidate.neuron_id, candidate.neuron_id])
    }
}

struct FailingSelectionPolicy;

impl ActivationPolicy for FailingSelectionPolicy {
    fn fingerprint(&self) -> String {
        "failing-selection:v1".to_owned()
    }

    fn select(&self, _candidates: &[ActivationCandidate]) -> Result<Vec<NeuronId>, String> {
        Err("fixture policy failure".to_owned())
    }
}

fn one_edge_fixture() -> (SparseGraph, NeuronId) {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.5, 1)
        .unwrap();
    (graph, seed)
}

#[test]
fn duplicate_policy_output_is_rejected_and_partial_report_is_preserved() {
    let (mut graph, seed) = one_edge_fixture();
    let failure = ActivationEngine::run(
        &mut graph,
        &[seed],
        &Arc::new(BTreeMap::new()),
        &DuplicateSelectionPolicy,
        &AllowAllGate,
        budget(),
    )
    .unwrap_err();

    assert_eq!(
        failure.kind,
        neuralcore::ActivationErrorKind::InvalidPolicyOutput
    );
    assert_eq!(failure.report.activated_ids, vec![seed]);
    assert!(failure.continuation.is_some());
}

#[test]
fn policy_failure_preserves_partial_report_and_continuation() {
    let (mut graph, seed) = one_edge_fixture();
    let failure = ActivationEngine::run(
        &mut graph,
        &[seed],
        &Arc::new(BTreeMap::new()),
        &FailingSelectionPolicy,
        &AllowAllGate,
        budget(),
    )
    .unwrap_err();

    assert_eq!(
        failure.kind,
        neuralcore::ActivationErrorKind::Policy("fixture policy failure".to_owned())
    );
    assert_eq!(failure.report.activated_ids, vec![seed]);
    assert!(failure.continuation.is_some());
}

#[test]
fn continuation_rejects_external_graph_mutation_before_resume() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.75, 2)
        .unwrap();

    let regions = Arc::new(BTreeMap::new());
    let mut first_call_budget = budget();
    first_call_budget.max_step_advances_per_call = 1;
    let continuation = match ActivationEngine::run(
        &mut graph,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        first_call_budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => *continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspension"),
    };

    let extra = node(&mut graph);
    graph
        .add_synapse(seed, extra, SynapsePolarity::Excitatory, 0.25, 1)
        .unwrap();

    let failure = ActivationEngine::resume(
        &mut graph,
        continuation,
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget(),
    )
    .unwrap_err();
    assert_eq!(
        failure.kind,
        neuralcore::ActivationErrorKind::ContinuationGraphModified
    );
}

#[test]
fn continuation_rejects_changed_future_region_assignment() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.75, 2)
        .unwrap();

    let regions = Arc::new(BTreeMap::from([(target, RegionId::new(7))]));
    let mut first_call_budget = budget();
    first_call_budget.max_step_advances_per_call = 0;
    let continuation = match ActivationEngine::run(
        &mut graph,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        first_call_budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => *continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspension"),
    };

    let changed_regions = Arc::new(BTreeMap::from([(target, RegionId::new(8))]));
    let failure = ActivationEngine::resume(
        &mut graph,
        continuation,
        &changed_regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget(),
    )
    .unwrap_err();
    assert_eq!(
        failure.kind,
        neuralcore::ActivationErrorKind::ContinuationSettingsMismatch(
            "region assignments instance"
        )
    );
}

#[test]
fn failed_graph_mutation_does_not_invalidate_continuation() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    let synapse = graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.75, 2)
        .unwrap();

    let regions = Arc::new(BTreeMap::new());
    let mut first_call_budget = budget();
    first_call_budget.max_step_advances_per_call = 1;
    let continuation = match ActivationEngine::run(
        &mut graph,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        first_call_budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => *continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspension"),
    };

    assert!(
        graph
            .update_synapse(synapse, SynapsePolarity::Excitatory, f64::NAN, 1)
            .is_err()
    );

    let resumed = completed(
        ActivationEngine::resume(
            &mut graph,
            continuation,
            &regions,
            &TopKPerRegionPolicy::new(4),
            &AllowAllGate,
            budget(),
        )
        .unwrap(),
    );
    assert_eq!(resumed.stats.activated, 2);
}

#[test]
fn continuation_rejects_synapse_parameter_update_after_suspend() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    let synapse = graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.75, 2)
        .unwrap();

    let regions = Arc::new(BTreeMap::new());
    let mut first_call_budget = budget();
    first_call_budget.max_step_advances_per_call = 1;
    let continuation = match ActivationEngine::run(
        &mut graph,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        first_call_budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => *continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspension"),
    };

    graph
        .update_synapse(synapse, SynapsePolarity::Inhibitory, 0.25, 2)
        .unwrap();
    let failure = ActivationEngine::resume(
        &mut graph,
        continuation,
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget(),
    )
    .unwrap_err();
    assert_eq!(
        failure.kind,
        neuralcore::ActivationErrorKind::ContinuationGraphModified
    );
}

#[test]
fn continuation_rejects_synapse_removal_after_suspend() {
    let mut graph = new_graph();
    let seed = node(&mut graph);
    let target = node(&mut graph);
    let synapse = graph
        .add_synapse(seed, target, SynapsePolarity::Excitatory, 0.75, 2)
        .unwrap();

    let regions = Arc::new(BTreeMap::new());
    let mut first_call_budget = budget();
    first_call_budget.max_step_advances_per_call = 1;
    let continuation = match ActivationEngine::run(
        &mut graph,
        &[seed],
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        first_call_budget,
    )
    .unwrap()
    {
        ActivationOutcome::Suspended { continuation, .. } => *continuation,
        ActivationOutcome::Completed(_) => panic!("expected suspension"),
    };

    graph.remove_synapse(synapse).unwrap();
    let failure = ActivationEngine::resume(
        &mut graph,
        continuation,
        &regions,
        &TopKPerRegionPolicy::new(4),
        &AllowAllGate,
        budget(),
    )
    .unwrap_err();
    assert_eq!(
        failure.kind,
        neuralcore::ActivationErrorKind::ContinuationGraphModified
    );
}
