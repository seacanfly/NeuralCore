//! Fixed-window activity homeostasis and bounded learning-event configuration.

use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fmt::{Display, Formatter};
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::domain::{GraphError, NeuronId, SimStep, SynapseId, SynapsePolarity};
use crate::graph::{SparseGraph, SynapseWeightOverlay};

/// Number of successful process calls in one homeostasis window.
pub const HOMEOSTASIS_WINDOW_STEPS: u32 = 10;
/// Default target activity in unique spikes per processed step.
pub const DEFAULT_TARGET_RATE_PER_STEP: f64 = 0.2;
/// Default homeostasis gain.
pub const DEFAULT_HOMEOSTASIS_GAIN: f64 = 0.5;
/// Default multiplicative-factor lower bound.
pub const DEFAULT_HOMEOSTASIS_FACTOR_MIN: f64 = 0.5;
/// Default multiplicative-factor upper bound.
pub const DEFAULT_HOMEOSTASIS_FACTOR_MAX: f64 = 1.5;
/// Default synaptic weight maximum in nanoamps.
pub const DEFAULT_HOMEOSTASIS_WEIGHT_MAX_NA: f64 = 2.0;
/// Default retained learning-event count.
pub const DEFAULT_LEARNING_EVENT_LOG_CAPACITY: usize = 4_096;
/// Hard upper bound for retained learning events.
pub const MAX_LEARNING_EVENT_LOG_CAPACITY: usize = 1_000_000;

/// Configuration for ten-call multiplicative activity homeostasis.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct HomeostasisConfig {
    /// Target unique spikes per processed simulation step; finite and in [0, 1].
    pub target_rate_per_step: f64,
    /// Dimensionless correction gain; finite and in (0, 1].
    pub gain: f64,
    /// Minimum multiplicative factor; finite, positive and no greater than 1.
    pub factor_min: f64,
    /// Maximum multiplicative factor; finite and no less than 1.
    pub factor_max: f64,
    /// Minimum permitted excitatory synaptic weight in nanoamps.
    pub weight_min_na: f64,
    /// Maximum permitted excitatory synaptic weight in nanoamps.
    pub weight_max_na: f64,
}

impl Default for HomeostasisConfig {
    fn default() -> Self {
        Self {
            target_rate_per_step: DEFAULT_TARGET_RATE_PER_STEP,
            gain: DEFAULT_HOMEOSTASIS_GAIN,
            factor_min: DEFAULT_HOMEOSTASIS_FACTOR_MIN,
            factor_max: DEFAULT_HOMEOSTASIS_FACTOR_MAX,
            weight_min_na: 0.0,
            weight_max_na: DEFAULT_HOMEOSTASIS_WEIGHT_MAX_NA,
        }
    }
}

impl HomeostasisConfig {
    /// Validate all finite ranges and the neutral-factor invariant.
    pub fn validate(self) -> Result<(), HomeostasisError> {
        let values = [
            self.target_rate_per_step,
            self.gain,
            self.factor_min,
            self.factor_max,
            self.weight_min_na,
            self.weight_max_na,
        ];
        if values.iter().any(|value| !value.is_finite())
            || !(0.0..=1.0).contains(&self.target_rate_per_step)
            || self.gain <= 0.0
            || self.gain > 1.0
            || self.factor_min <= 0.0
            || self.factor_min > 1.0
            || self.factor_max < 1.0
            || self.factor_min > self.factor_max
            || self.weight_min_na < 0.0
            || self.weight_min_na >= self.weight_max_na
        {
            return Err(HomeostasisError::InvalidConfig);
        }
        Ok(())
    }
}

/// Configuration and validation errors for the M06-003 plasticity primitives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HomeostasisError {
    InvalidConfig,
    InvalidEventLogCapacity,
    InvalidPopulation,
    GraphIdentityMismatch,
    StepMismatch { expected: SimStep, actual: SimStep },
    StepNotContiguous { expected: SimStep, actual: SimStep },
    StepOverflow,
    CounterOverflow,
    DuplicateSpike(NeuronId),
    WeightOutsideBounds(SynapseId),
    NumericalFailure,
    Graph(GraphError),
}

impl Display for HomeostasisError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidConfig => write!(formatter, "invalid homeostasis configuration"),
            Self::InvalidEventLogCapacity => {
                write!(formatter, "invalid learning-event log capacity")
            }
            Self::InvalidPopulation => write!(
                formatter,
                "homeostasis population must be non-empty and duplicate-free"
            ),
            Self::GraphIdentityMismatch => write!(
                formatter,
                "homeostasis engine is bound to a different graph instance"
            ),
            Self::StepMismatch { expected, actual } => write!(
                formatter,
                "homeostasis step mismatch: expected {expected:?}, got {actual:?}"
            ),
            Self::StepNotContiguous { expected, actual } => write!(
                formatter,
                "homeostasis requires consecutive steps: expected {expected:?}, got {actual:?}"
            ),
            Self::StepOverflow => write!(formatter, "homeostasis step counter overflow"),
            Self::CounterOverflow => write!(formatter, "homeostasis window counter overflow"),
            Self::DuplicateSpike(id) => write!(formatter, "duplicate spike ID: {id:?}"),
            Self::WeightOutsideBounds(id) => write!(
                formatter,
                "synapse weight is outside homeostasis bounds: {id:?}"
            ),
            Self::NumericalFailure => write!(
                formatter,
                "homeostasis arithmetic produced a non-finite value"
            ),
            Self::Graph(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for HomeostasisError {}

impl From<GraphError> for HomeostasisError {
    fn from(value: GraphError) -> Self {
        Self::Graph(value)
    }
}

/// Capacity policy for the bounded FIFO learning-event log.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LearningEventLogConfig {
    pub capacity: usize,
}

impl Default for LearningEventLogConfig {
    fn default() -> Self {
        Self {
            capacity: DEFAULT_LEARNING_EVENT_LOG_CAPACITY,
        }
    }
}

impl LearningEventLogConfig {
    pub fn new(capacity: usize) -> Result<Self, HomeostasisError> {
        let config = Self { capacity };
        config.validate()?;
        Ok(config)
    }

    pub fn validate(self) -> Result<(), HomeostasisError> {
        if !(1..=MAX_LEARNING_EVENT_LOG_CAPACITY).contains(&self.capacity) {
            return Err(HomeostasisError::InvalidEventLogCapacity);
        }
        Ok(())
    }
}

/// Reason for an actual homeostatic synaptic weight change.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HomeostasisUpdateReason {
    BelowTargetPotentiation,
    AboveTargetDepression,
}

/// One changed excitatory synapse, ordered by SynapseId.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct HomeostasisWeightUpdate {
    pub synapse_id: SynapseId,
    pub old_weight_na: f64,
    pub new_weight_na: f64,
    pub delta_na: f64,
    pub reason: HomeostasisUpdateReason,
}

/// One population member's accumulated unique spike count in the active window.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeostasisSpikeCountSnapshot {
    pub neuron_id: NeuronId,
    pub spike_count: u32,
}

/// Portable state of a homeostasis engine, including its partially completed window.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HomeostasisEngineSnapshot {
    pub config: HomeostasisConfig,
    pub population: Vec<NeuronId>,
    pub spike_counts: Vec<HomeostasisSpikeCountSnapshot>,
    pub processed_calls_in_window: u32,
    pub last_processed_step: Option<SimStep>,
}

/// Result of one successfully processed homeostasis call.
#[derive(Debug, Clone, PartialEq)]
pub struct HomeostasisStepReport {
    pub step: SimStep,
    pub population_size: usize,
    pub processed_calls_in_window: u32,
    pub window_completed: bool,
    pub weight_updates: Vec<HomeostasisWeightUpdate>,
}

/// Stateful fixed-population, fixed-window homeostatic controller.
#[derive(Debug)]
pub struct HomeostasisEngine {
    config: HomeostasisConfig,
    population: Vec<NeuronId>,
    spike_counts: BTreeMap<NeuronId, u32>,
    processed_calls_in_window: u32,
    last_processed_step: Option<SimStep>,
    graph_identity: Option<Arc<u8>>,
}

impl HomeostasisEngine {
    pub(crate) fn staged_clone(&self) -> Self {
        Self {
            config: self.config,
            population: self.population.clone(),
            spike_counts: self.spike_counts.clone(),
            processed_calls_in_window: self.processed_calls_in_window,
            last_processed_step: self.last_processed_step,
            graph_identity: self.graph_identity.clone(),
        }
    }

    /// Bind an immutable, non-empty population to a live graph.
    pub fn new(
        config: HomeostasisConfig,
        mut population: Vec<NeuronId>,
        graph: &SparseGraph,
    ) -> Result<Self, HomeostasisError> {
        config.validate()?;
        if population.is_empty() {
            return Err(HomeostasisError::InvalidPopulation);
        }
        population.sort_unstable();
        if population.windows(2).any(|pair| pair[0] == pair[1]) {
            return Err(HomeostasisError::InvalidPopulation);
        }
        for neuron_id in &population {
            graph.query_neuron(*neuron_id)?;
        }
        let spike_counts = population.iter().copied().map(|id| (id, 0)).collect();
        Ok(Self {
            config,
            population,
            spike_counts,
            processed_calls_in_window: 0,
            last_processed_step: None,
            graph_identity: Some(graph.identity_token()),
        })
    }

    pub fn config(&self) -> HomeostasisConfig {
        self.config
    }

    pub fn population(&self) -> &[NeuronId] {
        &self.population
    }

    pub fn processed_calls_in_window(&self) -> u32 {
        self.processed_calls_in_window
    }

    pub fn spike_count(&self, neuron_id: NeuronId) -> Option<u32> {
        self.spike_counts.get(&neuron_id).copied()
    }

    pub fn last_processed_step(&self) -> Option<SimStep> {
        self.last_processed_step
    }

    pub fn snapshot(&self) -> HomeostasisEngineSnapshot {
        HomeostasisEngineSnapshot {
            config: self.config,
            population: self.population.clone(),
            spike_counts: self
                .population
                .iter()
                .map(|neuron_id| HomeostasisSpikeCountSnapshot {
                    neuron_id: *neuron_id,
                    spike_count: self
                        .spike_counts
                        .get(neuron_id)
                        .copied()
                        .unwrap_or_default(),
                })
                .collect(),
            processed_calls_in_window: self.processed_calls_in_window,
            last_processed_step: self.last_processed_step,
        }
    }

    pub fn restore(
        snapshot: HomeostasisEngineSnapshot,
        graph: &SparseGraph,
    ) -> Result<Self, HomeostasisError> {
        snapshot.config.validate()?;
        if snapshot.population.is_empty()
            || snapshot
                .population
                .windows(2)
                .any(|pair| pair[0] >= pair[1])
            || snapshot.processed_calls_in_window >= HOMEOSTASIS_WINDOW_STEPS
            || snapshot.spike_counts.len() != snapshot.population.len()
            || (snapshot.processed_calls_in_window > 0 && snapshot.last_processed_step.is_none())
        {
            return Err(HomeostasisError::InvalidPopulation);
        }
        if snapshot.last_processed_step.is_some_and(|last| {
            last > graph.current_step()
                || graph.current_step().value().saturating_sub(last.value()) > 1
        }) {
            return Err(HomeostasisError::StepMismatch {
                expected: graph.current_step(),
                actual: snapshot.last_processed_step.unwrap_or(graph.current_step()),
            });
        }
        let mut spike_counts = BTreeMap::new();
        for (population_id, count) in snapshot.population.iter().zip(&snapshot.spike_counts) {
            if count.neuron_id != *population_id
                || count.spike_count > snapshot.processed_calls_in_window
            {
                return Err(HomeostasisError::InvalidPopulation);
            }
            graph.query_neuron(*population_id)?;
            spike_counts.insert(*population_id, count.spike_count);
        }
        Ok(Self {
            config: snapshot.config,
            population: snapshot.population,
            spike_counts,
            processed_calls_in_window: snapshot.processed_calls_in_window,
            last_processed_step: snapshot.last_processed_step,
            graph_identity: Some(graph.identity_token()),
        })
    }

    /// Process one complete spike set. State and graph weights commit only after
    /// all validation, arithmetic and the single atomic graph batch succeed.
    pub fn process_step(
        &mut self,
        graph: &mut SparseGraph,
        step: SimStep,
        spikes: &[NeuronId],
    ) -> Result<HomeostasisStepReport, HomeostasisError> {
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
    ) -> Result<HomeostasisStepReport, HomeostasisError> {
        let graph_identity = graph.identity_token();
        if self
            .graph_identity
            .as_ref()
            .is_some_and(|bound| !Arc::ptr_eq(bound, &graph_identity))
        {
            return Err(HomeostasisError::GraphIdentityMismatch);
        }

        let graph_step = graph.current_step();
        if graph_step != step {
            return Err(HomeostasisError::StepMismatch {
                expected: graph_step,
                actual: step,
            });
        }
        if let Some(last) = self.last_processed_step {
            let expected_value = last
                .value()
                .checked_add(1)
                .ok_or(HomeostasisError::StepOverflow)?;
            let expected = SimStep::new(expected_value);
            if step != expected {
                return Err(HomeostasisError::StepNotContiguous {
                    expected,
                    actual: step,
                });
            }
        }

        let mut spike_set = BTreeSet::new();
        for neuron_id in spikes {
            if !spike_set.insert(*neuron_id) {
                return Err(HomeostasisError::DuplicateSpike(*neuron_id));
            }
            graph.query_neuron(*neuron_id)?;
        }
        // Revalidate every immutable population handle on every call. Graph
        // identity alone cannot detect same-graph removal and slot reuse.
        for neuron_id in &self.population {
            graph.query_neuron(*neuron_id)?;
        }

        let mut next_spike_counts = self.spike_counts.clone();
        for neuron_id in &spike_set {
            if let Some(count) = next_spike_counts.get_mut(neuron_id) {
                *count = count
                    .checked_add(1)
                    .ok_or(HomeostasisError::CounterOverflow)?;
            }
        }
        let next_calls = self
            .processed_calls_in_window
            .checked_add(1)
            .ok_or(HomeostasisError::CounterOverflow)?;
        let window_completed = next_calls == HOMEOSTASIS_WINDOW_STEPS;
        let mut weight_updates = Vec::new();

        if window_completed {
            for target in &self.population {
                let spike_count = *next_spike_counts
                    .get(target)
                    .ok_or(HomeostasisError::InvalidPopulation)?;
                let rate = f64::from(spike_count) / f64::from(HOMEOSTASIS_WINDOW_STEPS);
                let raw_factor = 1.0 + self.config.gain * (self.config.target_rate_per_step - rate);
                if !rate.is_finite() || !raw_factor.is_finite() {
                    return Err(HomeostasisError::NumericalFailure);
                }
                let factor = raw_factor.clamp(self.config.factor_min, self.config.factor_max);
                for synapse in overlay.incoming_synapses(graph, *target)? {
                    if synapse.polarity != SynapsePolarity::Excitatory {
                        continue;
                    }
                    let old_weight_na = synapse.weight_na;
                    if !old_weight_na.is_finite()
                        || old_weight_na < self.config.weight_min_na
                        || old_weight_na > self.config.weight_max_na
                    {
                        return Err(HomeostasisError::WeightOutsideBounds(synapse.id));
                    }
                    let raw_weight = factor * old_weight_na;
                    if !raw_weight.is_finite() {
                        return Err(HomeostasisError::NumericalFailure);
                    }
                    let new_weight_na =
                        raw_weight.clamp(self.config.weight_min_na, self.config.weight_max_na);
                    if new_weight_na != old_weight_na {
                        weight_updates.push(HomeostasisWeightUpdate {
                            synapse_id: synapse.id,
                            old_weight_na,
                            new_weight_na,
                            delta_na: new_weight_na - old_weight_na,
                            reason: if rate < self.config.target_rate_per_step {
                                HomeostasisUpdateReason::BelowTargetPotentiation
                            } else {
                                HomeostasisUpdateReason::AboveTargetDepression
                            },
                        });
                    }
                }
            }
            weight_updates.sort_by_key(|update| update.synapse_id);
        }

        for update in &weight_updates {
            overlay.set_weight(graph, update.synapse_id, update.new_weight_na)?;
        }

        if window_completed {
            for count in next_spike_counts.values_mut() {
                *count = 0;
            }
            self.processed_calls_in_window = 0;
        } else {
            self.processed_calls_in_window = next_calls;
        }
        self.spike_counts = next_spike_counts;
        self.last_processed_step = Some(step);
        self.graph_identity = Some(graph_identity);

        Ok(HomeostasisStepReport {
            step,
            population_size: self.population.len(),
            processed_calls_in_window: self.processed_calls_in_window,
            window_completed,
            weight_updates,
        })
    }
}
