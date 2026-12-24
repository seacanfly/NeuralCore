//! Deterministic pair-based spike-timing-dependent plasticity (STDP).
//!
//! The engine consumes one complete neuron-spike set while the graph is at the
//! same simulation step. It computes candidate traces and weights off-graph,
//! applies one atomic weight batch, and commits traces only after graph success.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::domain::{GraphError, NeuronId, SimStep, SynapseId};
use crate::graph::{SparseGraph, SynapseWeightOverlay};

pub const STDP_SNAPSHOT_SCHEMA_VERSION: u32 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StdpConfig {
    pub a_plus_na: f64,
    pub a_minus_na: f64,
    pub tau_pre_steps: f64,
    pub tau_post_steps: f64,
    pub w_min_na: f64,
    pub w_max_na: f64,
}

impl StdpConfig {
    pub fn validate(self) -> Result<(), StdpError> {
        let finite = [
            self.a_plus_na,
            self.a_minus_na,
            self.tau_pre_steps,
            self.tau_post_steps,
            self.w_min_na,
            self.w_max_na,
        ];
        if finite.iter().any(|value| !value.is_finite())
            || self.a_plus_na < 0.0
            || self.a_minus_na < 0.0
            || self.tau_pre_steps <= 0.0
            || self.tau_post_steps <= 0.0
            || self.w_min_na < 0.0
            || self.w_max_na < self.w_min_na
        {
            return Err(StdpError::InvalidConfig);
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct TraceState {
    pre_trace: f64,
    post_trace: f64,
    last_trace_step: SimStep,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct StdpTraceSnapshot {
    pub synapse_id: SynapseId,
    pub pre_trace: f64,
    pub post_trace: f64,
    pub last_trace_step: SimStep,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StdpEngineSnapshot {
    pub schema_version: u32,
    pub config: StdpConfig,
    pub enabled: bool,
    pub traces_initialized: bool,
    pub last_processed_step: Option<SimStep>,
    pub traces: Vec<StdpTraceSnapshot>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StdpWeightUpdate {
    pub synapse_id: SynapseId,
    pub old_weight_na: f64,
    pub new_weight_na: f64,
    pub delta_na: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct StdpStepReport {
    pub step: SimStep,
    pub enabled: bool,
    pub spike_count: usize,
    pub trace_count: usize,
    pub weight_updates: Vec<StdpWeightUpdate>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum StdpError {
    InvalidConfig,
    InvalidTrace,
    InvalidSnapshotVersion(u32),
    SnapshotStepMismatch,
    GraphIdentityMismatch,
    DuplicateSpike(NeuronId),
    StepMismatch {
        graph: SimStep,
        requested: SimStep,
    },
    StepNotIncreasing {
        previous: SimStep,
        requested: SimStep,
    },
    StaleTrace(SynapseId),
    WeightOutsideBounds(SynapseId),
    NumericalOverflow,
    Graph(GraphError),
}

impl From<GraphError> for StdpError {
    fn from(value: GraphError) -> Self {
        Self::Graph(value)
    }
}

impl std::fmt::Display for StdpError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig => write!(formatter, "invalid STDP configuration"),
            Self::InvalidTrace => write!(formatter, "invalid STDP trace state"),
            Self::InvalidSnapshotVersion(version) => {
                write!(formatter, "unsupported STDP snapshot version {version}")
            }
            Self::SnapshotStepMismatch => {
                write!(formatter, "STDP snapshot step does not match graph step")
            }
            Self::GraphIdentityMismatch => {
                write!(
                    formatter,
                    "STDP engine is bound to a different graph instance"
                )
            }
            Self::DuplicateSpike(id) => write!(formatter, "duplicate spike in step: {id:?}"),
            Self::StepMismatch { graph, requested } => {
                write!(
                    formatter,
                    "STDP step {requested:?} differs from graph step {graph:?}"
                )
            }
            Self::StepNotIncreasing {
                previous,
                requested,
            } => write!(
                formatter,
                "STDP step {requested:?} is not after previous step {previous:?}"
            ),
            Self::StaleTrace(id) => write!(formatter, "STDP trace references stale synapse {id:?}"),
            Self::WeightOutsideBounds(id) => {
                write!(
                    formatter,
                    "synapse {id:?} weight is outside configured bounds"
                )
            }
            Self::NumericalOverflow => write!(formatter, "STDP numeric operation was non-finite"),
            Self::Graph(error) => write!(formatter, "graph update failed: {error}"),
        }
    }
}

impl std::error::Error for StdpError {}

#[derive(Debug)]
pub struct StdpEngine {
    config: StdpConfig,
    enabled: bool,
    last_processed_step: Option<SimStep>,
    traces: BTreeMap<SynapseId, TraceState>,
    traces_initialized: bool,
    graph_identity: Option<Arc<u8>>,
}

impl StdpEngine {
    pub(crate) fn staged_clone(&self) -> Self {
        Self {
            config: self.config,
            enabled: self.enabled,
            last_processed_step: self.last_processed_step,
            traces: self.traces.clone(),
            traces_initialized: self.traces_initialized,
            graph_identity: self.graph_identity.clone(),
        }
    }

    pub fn new(config: StdpConfig) -> Result<Self, StdpError> {
        config.validate()?;
        Ok(Self {
            config,
            enabled: true,
            last_processed_step: None,
            traces: BTreeMap::new(),
            traces_initialized: false,
            graph_identity: None,
        })
    }

    pub fn config(&self) -> StdpConfig {
        self.config
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn last_processed_step(&self) -> Option<SimStep> {
        self.last_processed_step
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        if !enabled {
            self.traces.clear();
            self.traces_initialized = false;
        }
        self.enabled = enabled;
    }

    pub fn process_step(
        &mut self,
        graph: &mut SparseGraph,
        step: SimStep,
        spikes: &[NeuronId],
    ) -> Result<StdpStepReport, StdpError> {
        let mut staged = self.staged_clone();
        let mut overlay = SynapseWeightOverlay::default();
        let report = staged.process_step_with_overlay(graph, &mut overlay, step, spikes)?;
        graph.update_synapse_weights_atomic(&overlay.updates())?;
        *self = staged;
        Ok(report)
    }

    pub(crate) fn process_step_with_overlay(
        &mut self,
        graph: &SparseGraph,
        overlay: &mut SynapseWeightOverlay,
        step: SimStep,
        spikes: &[NeuronId],
    ) -> Result<StdpStepReport, StdpError> {
        let graph_identity = graph.identity_token();
        if self
            .graph_identity
            .as_ref()
            .is_some_and(|identity| !Arc::ptr_eq(identity, &graph_identity))
        {
            return Err(StdpError::GraphIdentityMismatch);
        }
        if graph.current_step() != step {
            return Err(StdpError::StepMismatch {
                graph: graph.current_step(),
                requested: step,
            });
        }
        if let Some(previous) = self.last_processed_step
            && step <= previous
        {
            return Err(StdpError::StepNotIncreasing {
                previous,
                requested: step,
            });
        }

        let mut spike_set = BTreeSet::new();
        for id in spikes {
            if !spike_set.insert(*id) {
                return Err(StdpError::DuplicateSpike(*id));
            }
            graph.query_neuron(*id)?;
        }

        if !self.enabled {
            self.traces.clear();
            self.traces_initialized = false;
            self.last_processed_step = Some(step);
            self.graph_identity = Some(graph_identity);
            return Ok(StdpStepReport {
                step,
                enabled: false,
                spike_count: spike_set.len(),
                trace_count: 0,
                weight_updates: Vec::new(),
            });
        }

        let synapses = overlay.all_synapses(graph);
        let live_ids: BTreeSet<_> = synapses.iter().map(|synapse| synapse.id).collect();
        if let Some(stale) = self.traces.keys().find(|id| !live_ids.contains(id)) {
            return Err(StdpError::StaleTrace(*stale));
        }

        let mut next_traces = BTreeMap::new();
        let mut updates = Vec::new();
        for synapse in synapses {
            let old_trace = self.traces.get(&synapse.id).copied().unwrap_or(TraceState {
                pre_trace: 0.0,
                post_trace: 0.0,
                last_trace_step: step,
            });
            let elapsed = step
                .value()
                .checked_sub(old_trace.last_trace_step.value())
                .ok_or(StdpError::InvalidTrace)? as f64;
            let pre_before = old_trace.pre_trace * (-elapsed / self.config.tau_pre_steps).exp();
            let post_before = old_trace.post_trace * (-elapsed / self.config.tau_post_steps).exp();
            if !pre_before.is_finite()
                || !post_before.is_finite()
                || pre_before < 0.0
                || post_before < 0.0
            {
                return Err(StdpError::NumericalOverflow);
            }

            let source_spiked = spike_set.contains(&synapse.source);
            let target_spiked = spike_set.contains(&synapse.target);
            let mut delta = 0.0;
            if source_spiked {
                delta -= self.config.a_minus_na * post_before;
            }
            if target_spiked {
                delta += self.config.a_plus_na * pre_before;
            }
            if !delta.is_finite() {
                return Err(StdpError::NumericalOverflow);
            }

            let next_pre = pre_before + if source_spiked { 1.0 } else { 0.0 };
            let next_post = post_before + if target_spiked { 1.0 } else { 0.0 };
            if !next_pre.is_finite() || !next_post.is_finite() {
                return Err(StdpError::NumericalOverflow);
            }
            next_traces.insert(
                synapse.id,
                TraceState {
                    pre_trace: next_pre,
                    post_trace: next_post,
                    last_trace_step: step,
                },
            );

            if source_spiked || target_spiked {
                if synapse.weight_na < self.config.w_min_na
                    || synapse.weight_na > self.config.w_max_na
                {
                    return Err(StdpError::WeightOutsideBounds(synapse.id));
                }
                let candidate = synapse.weight_na + delta;
                if !candidate.is_finite() {
                    return Err(StdpError::NumericalOverflow);
                }
                let new_weight = candidate.clamp(self.config.w_min_na, self.config.w_max_na);
                if !new_weight.is_finite() {
                    return Err(StdpError::NumericalOverflow);
                }
                updates.push(StdpWeightUpdate {
                    synapse_id: synapse.id,
                    old_weight_na: synapse.weight_na,
                    new_weight_na: new_weight,
                    delta_na: delta,
                });
            }
        }

        for update in &updates {
            overlay.set_weight(graph, update.synapse_id, update.new_weight_na)?;
        }
        self.traces = next_traces;
        self.traces_initialized = true;
        self.last_processed_step = Some(step);
        self.graph_identity = Some(graph_identity);

        Ok(StdpStepReport {
            step,
            enabled: true,
            spike_count: spike_set.len(),
            trace_count: self.traces.len(),
            weight_updates: updates,
        })
    }

    pub fn snapshot(&self) -> StdpEngineSnapshot {
        StdpEngineSnapshot {
            schema_version: STDP_SNAPSHOT_SCHEMA_VERSION,
            config: self.config,
            enabled: self.enabled,
            traces_initialized: self.traces_initialized,
            last_processed_step: self.last_processed_step,
            traces: self
                .traces
                .iter()
                .map(|(synapse_id, trace)| StdpTraceSnapshot {
                    synapse_id: *synapse_id,
                    pre_trace: trace.pre_trace,
                    post_trace: trace.post_trace,
                    last_trace_step: trace.last_trace_step,
                })
                .collect(),
        }
    }

    pub fn restore(snapshot: StdpEngineSnapshot, graph: &SparseGraph) -> Result<Self, StdpError> {
        if snapshot.schema_version != STDP_SNAPSHOT_SCHEMA_VERSION {
            return Err(StdpError::InvalidSnapshotVersion(snapshot.schema_version));
        }
        snapshot.config.validate()?;
        if snapshot.last_processed_step.is_some_and(|last| {
            last > graph.current_step()
                || graph.current_step().value().saturating_sub(last.value()) > 1
        }) || (snapshot.last_processed_step.is_none() && graph.current_step() != SimStep::ZERO)
        {
            return Err(StdpError::SnapshotStepMismatch);
        }
        if (!snapshot.enabled && snapshot.traces_initialized)
            || (!snapshot.traces_initialized && !snapshot.traces.is_empty())
            || (snapshot.traces_initialized && snapshot.last_processed_step.is_none())
        {
            return Err(StdpError::InvalidTrace);
        }

        let mut traces = BTreeMap::new();
        let mut previous_id = None;
        for entry in snapshot.traces {
            if previous_id.is_some_and(|previous| previous >= entry.synapse_id) {
                return Err(StdpError::InvalidTrace);
            }
            previous_id = Some(entry.synapse_id);
            if !entry.pre_trace.is_finite()
                || !entry.post_trace.is_finite()
                || entry.pre_trace < 0.0
                || entry.post_trace < 0.0
                || snapshot.last_processed_step != Some(entry.last_trace_step)
            {
                return Err(StdpError::InvalidTrace);
            }
            graph.synapse(entry.synapse_id)?;
            traces.insert(
                entry.synapse_id,
                TraceState {
                    pre_trace: entry.pre_trace,
                    post_trace: entry.post_trace,
                    last_trace_step: entry.last_trace_step,
                },
            );
        }

        if snapshot.traces_initialized {
            let live_ids: BTreeSet<_> = graph
                .all_synapses()
                .iter()
                .map(|synapse| synapse.id)
                .collect();
            let snapshot_ids: BTreeSet<_> = traces.keys().copied().collect();
            if live_ids != snapshot_ids {
                return Err(StdpError::InvalidTrace);
            }
        }

        Ok(Self {
            config: snapshot.config,
            enabled: snapshot.enabled,
            last_processed_step: snapshot.last_processed_step,
            traces,
            traces_initialized: snapshot.traces_initialized,
            graph_identity: Some(graph.identity_token()),
        })
    }
}
