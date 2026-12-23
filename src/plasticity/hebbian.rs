//! Deterministic binary Oja-style Hebbian association for fixed-topology synapses.

use std::collections::BTreeSet;
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::domain::{GraphError, NeuronId, SimStep, SynapseId, SynapsePolarity};
use crate::graph::{SparseGraph, SynapseWeightOverlay};

/// Parameters for the bounded binary Oja-style Hebbian update.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HebbianConfig {
    /// Dimensionless learning rate. Must be finite and in (0, 1].
    pub eta: f64,
    /// Maximum permitted excitatory synapse magnitude in nanoamps.
    pub w_max_na: f64,
}

/// Portable state of the memoryless Hebbian engine.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HebbianEngineSnapshot {
    pub config: HebbianConfig,
    pub enabled: bool,
    pub last_processed_step: Option<SimStep>,
}

/// Why a synapse's weight changed during a Hebbian step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HebbianUpdateReason {
    /// Presynaptic and postsynaptic neurons both spiked in this step.
    CoActivityPotentiation,
    /// The postsynaptic neuron spiked but this presynaptic neuron did not.
    PostOnlyDepression,
}

/// One changed synapse weight, reported in stable SynapseId order.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HebbianWeightUpdate {
    pub synapse_id: SynapseId,
    pub old_weight_na: f64,
    pub new_weight_na: f64,
    pub delta_na: f64,
    pub reason: HebbianUpdateReason,
}

/// Summary of one successfully processed Hebbian simulation step.
#[derive(Debug, Clone, PartialEq)]
pub struct HebbianStepReport {
    pub step: SimStep,
    pub enabled: bool,
    pub spike_count: usize,
    /// Incoming excitatory edges inspected for active postsynaptic targets.
    pub visited_incoming_excitatory_count: usize,
    /// Number of changed records with CoActivityPotentiation reason.
    pub potentiated_count: usize,
    /// Number of changed records with PostOnlyDepression reason.
    pub depressed_count: usize,
    /// Changed records only; sorted by SynapseId.
    pub weight_updates: Vec<HebbianWeightUpdate>,
}

/// Failures from configuration, step validation or transactional graph updates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HebbianError {
    InvalidConfig,
    GraphIdentityMismatch,
    StepMismatch { expected: SimStep, actual: SimStep },
    StepNotIncreasing { last: SimStep, attempted: SimStep },
    DuplicateSpike(NeuronId),
    WeightOutsideBounds(SynapseId),
    NumericalFailure(SynapseId),
    Graph(GraphError),
}

impl Display for HebbianError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig => write!(formatter, "invalid Hebbian configuration"),
            Self::GraphIdentityMismatch => {
                write!(
                    formatter,
                    "Hebbian engine is bound to a different graph instance"
                )
            }
            Self::StepMismatch { expected, actual } => {
                write!(
                    formatter,
                    "Hebbian step mismatch: expected {expected:?}, got {actual:?}"
                )
            }
            Self::StepNotIncreasing { last, attempted } => write!(
                formatter,
                "Hebbian step must increase: last {last:?}, attempted {attempted:?}"
            ),
            Self::DuplicateSpike(id) => write!(formatter, "duplicate spike ID: {id:?}"),
            Self::WeightOutsideBounds(id) => {
                write!(
                    formatter,
                    "synapse weight is outside configured bounds: {id:?}"
                )
            }
            Self::NumericalFailure(id) => {
                write!(
                    formatter,
                    "non-finite or out-of-bounds Hebbian result: {id:?}"
                )
            }
            Self::Graph(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for HebbianError {}

impl From<GraphError> for HebbianError {
    fn from(value: GraphError) -> Self {
        Self::Graph(value)
    }
}

/// In-memory, graph-bound Hebbian engine.
///
/// The rule is memoryless per synapse. The engine stores only its graph-instance
/// binding and last processed step so duplicate or out-of-order calls are rejected.
#[derive(Debug)]
pub struct HebbianEngine {
    config: HebbianConfig,
    enabled: bool,
    graph_identity: Option<Arc<u8>>,
    last_processed_step: Option<SimStep>,
}

impl HebbianEngine {
    pub(crate) fn staged_clone(&self) -> Self {
        Self {
            config: self.config,
            enabled: self.enabled,
            graph_identity: self.graph_identity.clone(),
            last_processed_step: self.last_processed_step,
        }
    }

    pub fn new(config: HebbianConfig) -> Result<Self, HebbianError> {
        if !config.eta.is_finite()
            || config.eta <= 0.0
            || config.eta > 1.0
            || !config.w_max_na.is_finite()
            || config.w_max_na <= 0.0
        {
            return Err(HebbianError::InvalidConfig);
        }

        Ok(Self {
            config,
            enabled: true,
            graph_identity: None,
            last_processed_step: None,
        })
    }

    pub fn config(&self) -> HebbianConfig {
        self.config
    }

    pub fn snapshot(&self) -> HebbianEngineSnapshot {
        HebbianEngineSnapshot {
            config: self.config,
            enabled: self.enabled,
            last_processed_step: self.last_processed_step,
        }
    }

    pub fn restore(
        snapshot: HebbianEngineSnapshot,
        graph: &SparseGraph,
    ) -> Result<Self, HebbianError> {
        if snapshot.last_processed_step.is_some_and(|last| {
            last > graph.current_step()
                || graph.current_step().value().saturating_sub(last.value()) > 1
        }) {
            return Err(HebbianError::StepMismatch {
                expected: graph.current_step(),
                actual: snapshot.last_processed_step.unwrap_or(graph.current_step()),
            });
        }
        let mut engine = Self::new(snapshot.config)?;
        engine.enabled = snapshot.enabled;
        engine.last_processed_step = snapshot.last_processed_step;
        engine.graph_identity = Some(graph.identity_token());
        Ok(engine)
    }

    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn process_step(
        &mut self,
        graph: &mut SparseGraph,
        step: SimStep,
        spikes: &[NeuronId],
    ) -> Result<HebbianStepReport, HebbianError> {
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
    ) -> Result<HebbianStepReport, HebbianError> {
        let graph_step = graph.current_step();
        if graph_step != step {
            return Err(HebbianError::StepMismatch {
                expected: graph_step,
                actual: step,
            });
        }

        let graph_identity = graph.identity_token();
        if self
            .graph_identity
            .as_ref()
            .is_some_and(|bound| !Arc::ptr_eq(bound, &graph_identity))
        {
            return Err(HebbianError::GraphIdentityMismatch);
        }

        if let Some(last) = self.last_processed_step
            && step <= last
        {
            return Err(HebbianError::StepNotIncreasing {
                last,
                attempted: step,
            });
        }

        let mut spike_set = BTreeSet::new();
        for neuron_id in spikes {
            if !spike_set.insert(*neuron_id) {
                return Err(HebbianError::DuplicateSpike(*neuron_id));
            }
            graph.query_neuron(*neuron_id)?;
        }

        if !self.enabled {
            self.graph_identity = Some(graph_identity);
            self.last_processed_step = Some(step);
            return Ok(HebbianStepReport {
                step,
                enabled: false,
                spike_count: spike_set.len(),
                visited_incoming_excitatory_count: 0,
                potentiated_count: 0,
                depressed_count: 0,
                weight_updates: Vec::new(),
            });
        }

        let mut visited_incoming_excitatory_count = 0_usize;
        let mut weight_updates = Vec::new();

        for target in &spike_set {
            for synapse in overlay.incoming_synapses(graph, *target)? {
                if synapse.polarity != SynapsePolarity::Excitatory {
                    continue;
                }

                visited_incoming_excitatory_count += 1;
                let old_weight_na = synapse.weight_na;
                if !old_weight_na.is_finite()
                    || old_weight_na < 0.0
                    || old_weight_na > self.config.w_max_na
                {
                    return Err(HebbianError::WeightOutsideBounds(synapse.id));
                }

                let normalized_weight = old_weight_na / self.config.w_max_na;
                let source_active = spike_set.contains(&synapse.source);
                let presynaptic_activity = if source_active { 1.0 } else { 0.0 };
                let updated_normalized_weight = normalized_weight
                    + self.config.eta * (presynaptic_activity - normalized_weight);
                let new_weight_na = self.config.w_max_na * updated_normalized_weight;

                if !updated_normalized_weight.is_finite()
                    || !(0.0..=1.0).contains(&updated_normalized_weight)
                    || !new_weight_na.is_finite()
                    || !(0.0..=self.config.w_max_na).contains(&new_weight_na)
                {
                    return Err(HebbianError::NumericalFailure(synapse.id));
                }

                if new_weight_na != old_weight_na {
                    weight_updates.push(HebbianWeightUpdate {
                        synapse_id: synapse.id,
                        old_weight_na,
                        new_weight_na,
                        delta_na: new_weight_na - old_weight_na,
                        reason: if source_active {
                            HebbianUpdateReason::CoActivityPotentiation
                        } else {
                            HebbianUpdateReason::PostOnlyDepression
                        },
                    });
                }
            }
        }

        weight_updates.sort_by_key(|update| update.synapse_id);
        for update in &weight_updates {
            overlay.set_weight(graph, update.synapse_id, update.new_weight_na)?;
        }

        let potentiated_count = weight_updates
            .iter()
            .filter(|update| update.reason == HebbianUpdateReason::CoActivityPotentiation)
            .count();
        let depressed_count = weight_updates.len() - potentiated_count;

        self.graph_identity = Some(graph_identity);
        self.last_processed_step = Some(step);

        Ok(HebbianStepReport {
            step,
            enabled: true,
            spike_count: spike_set.len(),
            visited_incoming_excitatory_count,
            potentiated_count,
            depressed_count,
            weight_updates,
        })
    }
}
