//! Public domain values for selective sparse activation.

use std::collections::BTreeSet;

use super::graph::{NeuronId, SynapseId};

/// External activation region. Unassigned neurons use the default region.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub struct RegionId(u32);

impl RegionId {
    pub const DEFAULT: Self = Self(0);
    pub const fn new(value: u32) -> Self {
        Self(value)
    }
    pub const fn value(self) -> u32 {
        self.0
    }
}

/// Per-call and per-episode activation limits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ActivationBudget {
    pub max_depth: u32,
    pub max_events_per_step: usize,
    /// Includes accepted seeds.
    pub max_total_activations: usize,
    pub max_activations_per_region: usize,
    /// Number of sequential M03 graph steps allowed in this call.
    pub max_step_advances_per_call: usize,
}

impl Default for ActivationBudget {
    fn default() -> Self {
        Self {
            max_depth: 32,
            max_events_per_step: 100_000,
            max_total_activations: 10_000,
            max_activations_per_region: 10_000,
            max_step_advances_per_call: 10_000,
        }
    }
}

/// One candidate presented to a replaceable input gate or activation policy.
#[derive(Debug, Clone, PartialEq)]
pub struct ActivationCandidate {
    pub neuron_id: NeuronId,
    pub region_id: RegionId,
    pub depth: u32,
    pub score_na: f64,
    pub event_ids: Vec<u64>,
    pub sources: Vec<NeuronId>,
    pub synapse_ids: Vec<SynapseId>,
    pub primary_path: Vec<NeuronId>,
}

/// Result of a gate evaluation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateDecision {
    Accept,
    Reject { reason_code: String },
}

/// Final decision recorded for each seed or event-reached candidate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActivationDecision {
    Activated,
    InhibitedNonPositive,
    InhibitedThreshold,
    GateRejected,
    DepthLimit,
    AlreadyActivated,
    BudgetTruncated,
    InvalidScore,
    PolicyRejected,
}

/// Complete, deterministic explanation for one seed/candidate decision.
#[derive(Debug, Clone, PartialEq)]
pub struct ActivationTraceRecord {
    pub neuron_id: NeuronId,
    pub region_id: RegionId,
    pub depth: u32,
    pub score_na: Option<f64>,
    pub event_ids: Vec<u64>,
    pub sources: Vec<NeuronId>,
    pub synapse_ids: Vec<SynapseId>,
    pub primary_path: Vec<NeuronId>,
    pub decision: ActivationDecision,
    pub reason_code: String,
}

/// Counters for work performed by one activation episode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ActivationStats {
    pub visited_active_nodes: usize,
    pub processed_edges: usize,
    pub processed_events: usize,
    pub activated: usize,
    pub inhibited: usize,
    pub gate_rejected: usize,
    pub budget_truncated: usize,
    pub step_advances: usize,
    pub maximum_frontier: usize,
    /// The activation engine never exposes a whole-graph scan operation.
    pub full_graph_scan_count: usize,
}

/// Result and audit trace for an activation episode.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct ActivationReport {
    pub seed_ids: Vec<NeuronId>,
    pub activated_ids: Vec<NeuronId>,
    pub trace: Vec<ActivationTraceRecord>,
    pub stats: ActivationStats,
}

/// Recall and false-activation metrics calculated against caller-supplied labels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ActivationQualityMetrics {
    pub relevant_activated: usize,
    pub false_activations: usize,
    pub recall_at_k: Option<f64>,
    pub false_activation_rate: Option<f64>,
}

impl ActivationQualityMetrics {
    pub fn calculate(
        report: &ActivationReport,
        relevant_targets: &BTreeSet<NeuronId>,
        unrelated_population: usize,
    ) -> Self {
        let seeds: BTreeSet<_> = report.seed_ids.iter().copied().collect();
        let mut relevant_activated = 0usize;
        let mut false_activations = 0usize;

        for id in &report.activated_ids {
            if seeds.contains(id) {
                continue;
            }
            if relevant_targets.contains(id) {
                relevant_activated += 1;
            } else {
                false_activations += 1;
            }
        }

        let recall_at_k = if relevant_targets.is_empty() {
            None
        } else {
            Some(relevant_activated as f64 / relevant_targets.len() as f64)
        };
        let false_activation_rate = if unrelated_population == 0 {
            None
        } else {
            Some(false_activations as f64 / unrelated_population as f64)
        };

        Self {
            relevant_activated,
            false_activations,
            recall_at_k,
            false_activation_rate,
        }
    }
}
