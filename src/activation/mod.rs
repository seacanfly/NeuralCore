//! Deterministic active-frontier propagation over the M03 sparse graph.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use crate::domain::{
    ActivationBudget, ActivationCandidate, ActivationDecision, ActivationReport,
    ActivationTraceRecord, GateDecision, GraphError, NeuronId, RegionId,
};
use crate::graph::SparseGraph;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ActivationErrorKind {
    InvalidBudget(&'static str),
    DuplicateSeed(NeuronId),
    GraphNotQuiescent { pending_events: usize },
    SeedAlreadyEmitted(NeuronId),
    Graph(GraphError),
    Policy(String),
    InvalidPolicyOutput,
    ContinuationGraphMismatch,
    ContinuationGraphModified,
    ContinuationSettingsMismatch(&'static str),
}

impl Display for ActivationErrorKind {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidBudget(reason) => write!(f, "invalid activation budget: {reason}"),
            Self::DuplicateSeed(id) => write!(f, "duplicate activation seed: {id:?}"),
            Self::GraphNotQuiescent { pending_events } => {
                write!(
                    f,
                    "activation episode requires an empty event queue ({pending_events} pending)"
                )
            }
            Self::SeedAlreadyEmitted(id) => {
                write!(f, "seed {id:?} already emitted at the current graph step")
            }
            Self::Graph(error) => Display::fmt(error, f),
            Self::Policy(reason) => write!(f, "activation policy failed: {reason}"),
            Self::InvalidPolicyOutput => write!(
                f,
                "activation policy returned a duplicate or unknown candidate"
            ),
            Self::ContinuationGraphMismatch => {
                write!(f, "continuation belongs to a different graph instance")
            }
            Self::ContinuationGraphModified => {
                write!(f, "graph was modified outside the activation continuation")
            }
            Self::ContinuationSettingsMismatch(reason) => {
                write!(f, "continuation settings changed: {reason}")
            }
        }
    }
}

impl Error for ActivationErrorKind {}

/// A failure preserves progress committed before the failure. A continuation
/// is supplied for runtime failures that occur after an episode has started.
#[derive(Debug)]
pub struct ActivationFailure {
    pub kind: ActivationErrorKind,
    pub report: Box<ActivationReport>,
    pub continuation: Option<Box<ActivationContinuation>>,
}

impl Display for ActivationFailure {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        Display::fmt(&self.kind, f)
    }
}

impl Error for ActivationFailure {}

#[derive(Debug)]
pub enum ActivationOutcome {
    Completed(Box<ActivationReport>),
    Suspended {
        report: Box<ActivationReport>,
        continuation: Box<ActivationContinuation>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct EpisodeLimits {
    max_depth: u32,
    max_events_per_step: usize,
    max_total_activations: usize,
    max_activations_per_region: usize,
}

impl From<ActivationBudget> for EpisodeLimits {
    fn from(value: ActivationBudget) -> Self {
        Self {
            max_depth: value.max_depth,
            max_events_per_step: value.max_events_per_step,
            max_total_activations: value.max_total_activations,
            max_activations_per_region: value.max_activations_per_region,
        }
    }
}

/// In-memory continuation. It is intentionally not serializable; M05 persists
/// only completed, quiescent episodes. The caller must not mutate the graph
/// between suspension and resume.
#[derive(Debug)]
/// A suspended episode is single-use. The caller must keep the same region-map
/// object alive and unchanged until resume; its address is used as an identity
/// token so the large map does not need to be cloned into the continuation.
pub struct ActivationContinuation {
    graph_identity: Arc<u8>,
    graph_revision: u128,
    region_map_identity: usize,
    region_assignments: BTreeMap<NeuronId, RegionId>,
    policy_fingerprint: String,
    gate_fingerprint: String,
    limits: EpisodeLimits,
    depths: BTreeMap<NeuronId, u32>,
    paths: BTreeMap<NeuronId, Vec<NeuronId>>,
    activated: BTreeSet<NeuronId>,
    region_counts: BTreeMap<RegionId, usize>,
    report: ActivationReport,
}

/// Replaceable deterministic candidate-selection policy.
pub trait ActivationPolicy {
    /// Stable key covering implementation and all behavior-affecting settings.
    fn fingerprint(&self) -> String;

    /// Return a unique subset of candidate IDs. The engine validates the result.
    fn select(&self, candidates: &[ActivationCandidate]) -> Result<Vec<NeuronId>, String>;

    fn rejection_decision(&self) -> ActivationDecision {
        ActivationDecision::PolicyRejected
    }
}

/// Replaceable input gate, evaluated before candidate selection.
pub trait InputGate {
    /// Stable key covering implementation and all behavior-affecting settings.
    fn fingerprint(&self) -> String;

    fn evaluate(&self, candidate: &ActivationCandidate) -> GateDecision;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct AllowAllGate;

impl InputGate for AllowAllGate {
    fn fingerprint(&self) -> String {
        "allow-all:v1".to_owned()
    }

    fn evaluate(&self, _candidate: &ActivationCandidate) -> GateDecision {
        GateDecision::Accept
    }
}

#[derive(Debug, Clone, Copy)]
pub struct TopKPerRegionPolicy {
    pub k: usize,
}

impl TopKPerRegionPolicy {
    pub const fn new(k: usize) -> Self {
        Self { k }
    }
}

impl ActivationPolicy for TopKPerRegionPolicy {
    fn fingerprint(&self) -> String {
        format!("top-k-per-region:v1:k={}", self.k)
    }

    fn select(&self, candidates: &[ActivationCandidate]) -> Result<Vec<NeuronId>, String> {
        let mut regions: BTreeMap<RegionId, Vec<&ActivationCandidate>> = BTreeMap::new();
        for candidate in candidates {
            regions
                .entry(candidate.region_id)
                .or_default()
                .push(candidate);
        }

        let mut selected = Vec::new();
        for group in regions.values_mut() {
            group.sort_by(|left, right| {
                right
                    .score_na
                    .total_cmp(&left.score_na)
                    .then_with(|| left.neuron_id.cmp(&right.neuron_id))
            });
            selected.extend(
                group
                    .iter()
                    .take(self.k)
                    .map(|candidate| candidate.neuron_id),
            );
        }
        Ok(selected)
    }

    fn rejection_decision(&self) -> ActivationDecision {
        ActivationDecision::PolicyRejected
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ThresholdInhibitionPolicy {
    pub threshold_na: f64,
}

impl ThresholdInhibitionPolicy {
    pub fn new(threshold_na: f64) -> Result<Self, ActivationFailure> {
        if threshold_na.is_finite() && threshold_na >= 0.0 {
            Ok(Self { threshold_na })
        } else {
            Err(failure(
                ActivationErrorKind::Policy("threshold must be finite and non-negative".to_owned()),
                ActivationReport::default(),
            ))
        }
    }
}

impl ActivationPolicy for ThresholdInhibitionPolicy {
    fn fingerprint(&self) -> String {
        format!("threshold-inhibition:v1:{:.17}", self.threshold_na)
    }

    fn select(&self, candidates: &[ActivationCandidate]) -> Result<Vec<NeuronId>, String> {
        Ok(candidates
            .iter()
            .filter(|candidate| candidate.score_na > self.threshold_na)
            .map(|candidate| candidate.neuron_id)
            .collect())
    }

    fn rejection_decision(&self) -> ActivationDecision {
        ActivationDecision::InhibitedThreshold
    }
}

/// Stateless coordinator for one activation episode at a time.
#[derive(Debug, Default, Clone, Copy)]
pub struct ActivationEngine;

impl ActivationEngine {
    pub fn run<P: ActivationPolicy, G: InputGate>(
        graph: &mut SparseGraph,
        seeds: &[NeuronId],
        regions: &BTreeMap<NeuronId, RegionId>,
        policy: &P,
        gate: &G,
        budget: ActivationBudget,
    ) -> Result<ActivationOutcome, ActivationFailure> {
        validate_budget(budget)?;
        let policy_fingerprint = policy.fingerprint();
        let gate_fingerprint = gate.fingerprint();
        if policy_fingerprint.is_empty() || gate_fingerprint.is_empty() {
            return Err(failure(
                ActivationErrorKind::Policy("policy/gate fingerprint must not be empty".to_owned()),
                ActivationReport::default(),
            ));
        }

        let pending = graph.pending_event_count();
        if pending != 0 {
            return Err(failure(
                ActivationErrorKind::GraphNotQuiescent {
                    pending_events: pending,
                },
                ActivationReport::default(),
            ));
        }

        let mut unique = BTreeSet::new();
        for seed in seeds {
            if !unique.insert(*seed) {
                return Err(failure(
                    ActivationErrorKind::DuplicateSeed(*seed),
                    ActivationReport::default(),
                ));
            }
            let summary = graph.query_neuron(*seed).map_err(|error| {
                failure(
                    ActivationErrorKind::Graph(error),
                    ActivationReport::default(),
                )
            })?;
            if summary.last_spike_step == Some(graph.current_step()) {
                return Err(failure(
                    ActivationErrorKind::SeedAlreadyEmitted(*seed),
                    ActivationReport::default(),
                ));
            }
        }

        let mut continuation = ActivationContinuation {
            graph_identity: graph.identity_token(),
            graph_revision: graph.mutation_revision(),
            region_map_identity: std::ptr::from_ref(regions) as usize,
            region_assignments: BTreeMap::new(),
            policy_fingerprint,
            gate_fingerprint,
            limits: budget.into(),
            depths: BTreeMap::new(),
            paths: BTreeMap::new(),
            activated: BTreeSet::new(),
            region_counts: BTreeMap::new(),
            report: ActivationReport {
                seed_ids: seeds.to_vec(),
                ..ActivationReport::default()
            },
        };

        let mut ordered_seeds = seeds.to_vec();
        ordered_seeds.sort();
        let mut seed_candidates = Vec::new();
        for seed in ordered_seeds {
            let candidate = ActivationCandidate {
                neuron_id: seed,
                region_id: region_of(&mut continuation, regions, seed),
                depth: 0,
                score_na: 0.0,
                event_ids: Vec::new(),
                sources: Vec::new(),
                synapse_ids: Vec::new(),
                primary_path: vec![seed],
            };
            match gate.evaluate(&candidate) {
                GateDecision::Accept => seed_candidates.push(candidate),
                GateDecision::Reject { reason_code } => {
                    push_trace(
                        &mut continuation.report,
                        &candidate,
                        ActivationDecision::GateRejected,
                        reason_code,
                    );
                    continuation.report.stats.gate_rejected += 1;
                }
            }
        }

        for candidate in seed_candidates {
            if !has_budget(&continuation, candidate.region_id, budget) {
                push_trace(
                    &mut continuation.report,
                    &candidate,
                    ActivationDecision::BudgetTruncated,
                    "seed_activation_budget",
                );
                continuation.report.stats.budget_truncated += 1;
                continue;
            }
            if let Err(kind) = activate_one(graph, &mut continuation, &candidate) {
                return Err(failure_with_continuation(kind, continuation));
            }
        }

        run_loop(
            graph,
            continuation,
            regions,
            policy,
            gate,
            budget.max_step_advances_per_call,
        )
    }

    pub fn resume<P: ActivationPolicy, G: InputGate>(
        graph: &mut SparseGraph,
        continuation: ActivationContinuation,
        regions: &BTreeMap<NeuronId, RegionId>,
        policy: &P,
        gate: &G,
        budget: ActivationBudget,
    ) -> Result<ActivationOutcome, ActivationFailure> {
        if let Err(error) = validate_budget(budget) {
            return Err(failure_with_continuation(error.kind, continuation));
        }
        if !Arc::ptr_eq(&continuation.graph_identity, &graph.identity_token()) {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationGraphMismatch,
                continuation,
            ));
        }
        if graph.mutation_revision() != continuation.graph_revision {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationGraphModified,
                continuation,
            ));
        }
        if continuation.region_map_identity != std::ptr::from_ref(regions) as usize {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationSettingsMismatch("region map instance"),
                continuation,
            ));
        }
        if continuation
            .region_assignments
            .iter()
            .any(|(id, expected)| {
                regions.get(id).copied().unwrap_or(RegionId::DEFAULT) != *expected
            })
        {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationSettingsMismatch("region assignments"),
                continuation,
            ));
        }
        if continuation.policy_fingerprint != policy.fingerprint() {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationSettingsMismatch("activation policy"),
                continuation,
            ));
        }
        if continuation.gate_fingerprint != gate.fingerprint() {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationSettingsMismatch("input gate"),
                continuation,
            ));
        }
        if continuation.limits != EpisodeLimits::from(budget) {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationSettingsMismatch("episode budgets"),
                continuation,
            ));
        }
        if !graph.has_pending_events() {
            return Err(failure_with_continuation(
                ActivationErrorKind::ContinuationSettingsMismatch("no pending event remains"),
                continuation,
            ));
        }

        run_loop(
            graph,
            continuation,
            regions,
            policy,
            gate,
            budget.max_step_advances_per_call,
        )
    }
}

fn validate_budget(budget: ActivationBudget) -> Result<(), ActivationFailure> {
    if budget.max_events_per_step == 0 {
        return Err(failure(
            ActivationErrorKind::InvalidBudget("max_events_per_step must be greater than zero"),
            ActivationReport::default(),
        ));
    }
    if budget.max_total_activations == 0 {
        return Err(failure(
            ActivationErrorKind::InvalidBudget("max_total_activations must be greater than zero"),
            ActivationReport::default(),
        ));
    }
    if budget.max_activations_per_region == 0 {
        return Err(failure(
            ActivationErrorKind::InvalidBudget(
                "max_activations_per_region must be greater than zero",
            ),
            ActivationReport::default(),
        ));
    }
    Ok(())
}

fn run_loop<P: ActivationPolicy, G: InputGate>(
    graph: &mut SparseGraph,
    mut continuation: ActivationContinuation,
    regions: &BTreeMap<NeuronId, RegionId>,
    policy: &P,
    gate: &G,
    max_step_advances: usize,
) -> Result<ActivationOutcome, ActivationFailure> {
    let mut advances = 0usize;
    while graph.has_pending_events() {
        if advances >= max_step_advances {
            let report = continuation.report.clone();
            return Ok(ActivationOutcome::Suspended {
                report: Box::new(report),
                continuation: Box::new(continuation),
            });
        }
        let next = match graph.current_step().checked_next() {
            Some(step) => step,
            None => {
                return Err(failure_with_continuation(
                    ActivationErrorKind::Graph(GraphError::StepOverflow),
                    continuation,
                ));
            }
        };
        let due = match graph.drain_due(next) {
            Ok(due) => {
                continuation.graph_revision = graph.mutation_revision();
                due
            }
            Err(error) => {
                return Err(failure_with_continuation(
                    ActivationErrorKind::Graph(error),
                    continuation,
                ));
            }
        };
        advances += 1;
        continuation.report.stats.step_advances += 1;
        if due.is_empty() {
            continue;
        }

        let processed_count = due.len().min(continuation.limits.max_events_per_step);
        continuation.report.stats.processed_events += processed_count;
        let mut grouped: BTreeMap<NeuronId, Vec<_>> = BTreeMap::new();
        for event in due.iter().take(processed_count) {
            grouped.entry(event.target).or_default().push(*event);
        }
        for event in due.iter().skip(processed_count) {
            let candidate = ActivationCandidate {
                neuron_id: event.target,
                region_id: region_of(&mut continuation, regions, event.target),
                depth: continuation
                    .depths
                    .get(&event.source)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(1),
                score_na: event.signed_current_na,
                event_ids: vec![event.event_id],
                sources: vec![event.source],
                synapse_ids: vec![event.synapse_id],
                primary_path: continuation
                    .paths
                    .get(&event.source)
                    .cloned()
                    .unwrap_or_default(),
            };
            push_trace(
                &mut continuation.report,
                &candidate,
                ActivationDecision::BudgetTruncated,
                "per_step_event_budget",
            );
            continuation.report.stats.budget_truncated += 1;
        }

        let mut eligible = Vec::new();
        for (target, events) in grouped {
            let mut score = 0.0f64;
            let mut event_ids = Vec::with_capacity(events.len());
            let mut sources = Vec::with_capacity(events.len());
            let mut synapse_ids = Vec::with_capacity(events.len());
            let mut primary: Option<(u32, NeuronId, crate::domain::SynapseId, u64)> = None;

            for event in &events {
                score += event.signed_current_na;
                event_ids.push(event.event_id);
                sources.push(event.source);
                synapse_ids.push(event.synapse_id);
                let depth = continuation
                    .depths
                    .get(&event.source)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(1);
                let key = (depth, event.source, event.synapse_id, event.event_id);
                if primary.as_ref().is_none_or(|current| key < *current) {
                    primary = Some(key);
                }
            }

            let (depth, source, _, _) = primary.expect("event group is non-empty");
            let mut path = continuation.paths.get(&source).cloned().unwrap_or_default();
            path.push(target);
            let candidate = ActivationCandidate {
                neuron_id: target,
                region_id: region_of(&mut continuation, regions, target),
                depth,
                score_na: score,
                event_ids,
                sources,
                synapse_ids,
                primary_path: path,
            };

            if continuation.activated.contains(&target) {
                push_trace(
                    &mut continuation.report,
                    &candidate,
                    ActivationDecision::AlreadyActivated,
                    "already_activated",
                );
                continue;
            }
            if !score.is_finite() {
                push_trace(
                    &mut continuation.report,
                    &candidate,
                    ActivationDecision::InvalidScore,
                    "non_finite_score",
                );
                continuation.report.stats.inhibited += 1;
                continue;
            }
            if score <= 0.0 {
                push_trace(
                    &mut continuation.report,
                    &candidate,
                    ActivationDecision::InhibitedNonPositive,
                    "non_positive_score",
                );
                continuation.report.stats.inhibited += 1;
                continue;
            }
            if depth > continuation.limits.max_depth {
                push_trace(
                    &mut continuation.report,
                    &candidate,
                    ActivationDecision::DepthLimit,
                    "maximum_depth",
                );
                continuation.report.stats.inhibited += 1;
                continue;
            }
            match gate.evaluate(&candidate) {
                GateDecision::Accept => eligible.push(candidate),
                GateDecision::Reject { reason_code } => {
                    push_trace(
                        &mut continuation.report,
                        &candidate,
                        ActivationDecision::GateRejected,
                        reason_code,
                    );
                    continuation.report.stats.gate_rejected += 1;
                }
            }
        }

        continuation.report.stats.maximum_frontier = continuation
            .report
            .stats
            .maximum_frontier
            .max(eligible.len());
        let selected = match policy.select(&eligible) {
            Ok(selected) => selected,
            Err(reason) => {
                return Err(failure_with_continuation(
                    ActivationErrorKind::Policy(reason),
                    continuation,
                ));
            }
        };
        let available: BTreeSet<_> = eligible
            .iter()
            .map(|candidate| candidate.neuron_id)
            .collect();
        let mut selected_set = BTreeSet::new();
        for id in &selected {
            if !available.contains(id) || !selected_set.insert(*id) {
                return Err(failure_with_continuation(
                    ActivationErrorKind::InvalidPolicyOutput,
                    continuation,
                ));
            }
        }

        for candidate in &eligible {
            if !selected_set.contains(&candidate.neuron_id) {
                let decision = policy.rejection_decision();
                push_trace(
                    &mut continuation.report,
                    candidate,
                    decision,
                    decision_code(decision),
                );
                match decision {
                    ActivationDecision::BudgetTruncated => {
                        continuation.report.stats.budget_truncated += 1
                    }
                    _ => continuation.report.stats.inhibited += 1,
                }
            }
        }

        let mut chosen: Vec<_> = eligible
            .into_iter()
            .filter(|candidate| selected_set.contains(&candidate.neuron_id))
            .collect();
        chosen.sort_by_key(|candidate| candidate.neuron_id);
        for candidate in chosen {
            let current_budget = ActivationBudget {
                max_depth: continuation.limits.max_depth,
                max_events_per_step: continuation.limits.max_events_per_step,
                max_total_activations: continuation.limits.max_total_activations,
                max_activations_per_region: continuation.limits.max_activations_per_region,
                max_step_advances_per_call: max_step_advances,
            };
            if !has_budget(&continuation, candidate.region_id, current_budget) {
                push_trace(
                    &mut continuation.report,
                    &candidate,
                    ActivationDecision::BudgetTruncated,
                    "activation_budget",
                );
                continuation.report.stats.budget_truncated += 1;
                continue;
            }
            if let Err(kind) = activate_one(graph, &mut continuation, &candidate) {
                return Err(failure_with_continuation(kind, continuation));
            }
        }
    }

    Ok(ActivationOutcome::Completed(Box::new(continuation.report)))
}

fn activate_one(
    graph: &mut SparseGraph,
    continuation: &mut ActivationContinuation,
    candidate: &ActivationCandidate,
) -> Result<(), ActivationErrorKind> {
    let outgoing = graph
        .outgoing_synapses(candidate.neuron_id)
        .map_err(ActivationErrorKind::Graph)?;
    graph
        .schedule_spike(candidate.neuron_id, graph.current_step())
        .map_err(ActivationErrorKind::Graph)?;
    continuation.graph_revision = graph.mutation_revision();
    continuation.report.stats.visited_active_nodes += 1;
    continuation.report.stats.processed_edges += outgoing.len();
    continuation.report.stats.activated += 1;
    continuation.report.activated_ids.push(candidate.neuron_id);
    continuation.activated.insert(candidate.neuron_id);
    continuation
        .depths
        .insert(candidate.neuron_id, candidate.depth);
    continuation
        .paths
        .insert(candidate.neuron_id, candidate.primary_path.clone());
    *continuation
        .region_counts
        .entry(candidate.region_id)
        .or_default() += 1;
    push_trace(
        &mut continuation.report,
        candidate,
        ActivationDecision::Activated,
        "activated",
    );
    Ok(())
}

fn has_budget(
    continuation: &ActivationContinuation,
    region: RegionId,
    budget: ActivationBudget,
) -> bool {
    continuation.report.stats.activated < budget.max_total_activations
        && continuation
            .region_counts
            .get(&region)
            .copied()
            .unwrap_or(0)
            < budget.max_activations_per_region
}

fn region_of(
    continuation: &mut ActivationContinuation,
    regions: &BTreeMap<NeuronId, RegionId>,
    id: NeuronId,
) -> RegionId {
    let region = regions.get(&id).copied().unwrap_or(RegionId::DEFAULT);
    continuation.region_assignments.insert(id, region);
    region
}

fn push_trace(
    report: &mut ActivationReport,
    candidate: &ActivationCandidate,
    decision: ActivationDecision,
    reason_code: impl Into<String>,
) {
    report.trace.push(ActivationTraceRecord {
        neuron_id: candidate.neuron_id,
        region_id: candidate.region_id,
        depth: candidate.depth,
        score_na: Some(candidate.score_na),
        event_ids: candidate.event_ids.clone(),
        sources: candidate.sources.clone(),
        synapse_ids: candidate.synapse_ids.clone(),
        primary_path: candidate.primary_path.clone(),
        decision,
        reason_code: reason_code.into(),
    });
}

fn decision_code(decision: ActivationDecision) -> &'static str {
    match decision {
        ActivationDecision::Activated => "activated",
        ActivationDecision::InhibitedNonPositive => "non_positive_score",
        ActivationDecision::InhibitedThreshold => "threshold",
        ActivationDecision::GateRejected => "gate_rejected",
        ActivationDecision::DepthLimit => "maximum_depth",
        ActivationDecision::AlreadyActivated => "already_activated",
        ActivationDecision::BudgetTruncated => "policy_or_budget_limit",
        ActivationDecision::InvalidScore => "invalid_score",
        ActivationDecision::PolicyRejected => "policy_rejected",
    }
}

fn failure(kind: ActivationErrorKind, report: ActivationReport) -> ActivationFailure {
    ActivationFailure {
        kind,
        report: Box::new(report),
        continuation: None,
    }
}

fn failure_with_continuation(
    kind: ActivationErrorKind,
    continuation: ActivationContinuation,
) -> ActivationFailure {
    ActivationFailure {
        kind,
        report: Box::new(continuation.report.clone()),
        continuation: Some(Box::new(continuation)),
    }
}
