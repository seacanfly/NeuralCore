//! Public domain values for sparse graph identity and event propagation.

use std::error::Error;
use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

/// Zero-based count of completed simulation steps.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
pub struct SimStep(u64);

impl SimStep {
    pub const ZERO: Self = Self(0);

    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    pub const fn value(self) -> u64 {
        self.0
    }

    pub fn checked_add(self, steps: u32) -> Option<Self> {
        self.0.checked_add(u64::from(steps)).map(Self)
    }

    pub(crate) fn checked_next(self) -> Option<Self> {
        self.0.checked_add(1).map(Self)
    }
}

/// Generation-safe identity for a neuron node in one in-memory graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct NeuronId {
    slot: u32,
    generation: u32,
}

impl NeuronId {
    pub(crate) const fn new(slot: u32, generation: u32) -> Self {
        Self { slot, generation }
    }

    pub const fn slot(self) -> u32 {
        self.slot
    }

    pub const fn generation(self) -> u32 {
        self.generation
    }
}

/// Generation-safe identity for a directed synapse in one in-memory graph.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SynapseId {
    slot: u32,
    generation: u32,
}

impl SynapseId {
    pub(crate) const fn new(slot: u32, generation: u32) -> Self {
        Self { slot, generation }
    }

    pub const fn slot(self) -> u32 {
        self.slot
    }

    pub const fn generation(self) -> u32 {
        self.generation
    }
}

/// Sign convention for a synapse's non-negative current magnitude.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SynapsePolarity {
    Excitatory,
    Inhibitory,
}

/// Immutable snapshot of one directed synapse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Synapse {
    pub id: SynapseId,
    pub source: NeuronId,
    pub target: NeuronId,
    pub polarity: SynapsePolarity,
    pub weight_na: f64,
    pub delay_steps: u32,
}

impl Synapse {
    pub fn signed_current_na(self) -> f64 {
        match self.polarity {
            SynapsePolarity::Excitatory => self.weight_na,
            SynapsePolarity::Inhibitory => -self.weight_na,
        }
    }
}

/// Event record returned when a source spike is scheduled across one synapse.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScheduledSynapticEvent {
    pub event_id: u64,
    pub source: NeuronId,
    pub target: NeuronId,
    pub synapse_id: SynapseId,
    pub emitted_at_step: SimStep,
    pub delivery_step: SimStep,
    pub signed_current_na: f64,
}

/// Event record returned when a queued event reaches its target step.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DeliveredSynapticEvent {
    pub event_id: u64,
    pub source: NeuronId,
    pub target: NeuronId,
    pub synapse_id: SynapseId,
    pub emitted_at_step: SimStep,
    pub delivery_step: SimStep,
    pub delivered_at_step: SimStep,
    pub signed_current_na: f64,
}

/// Why a previously scheduled delivery was cancelled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CancellationReason {
    SynapseRemoved,
    NeuronRemoved,
}

/// Trace record for a cancelled pending event.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CancelledSynapticEvent {
    pub event: ScheduledSynapticEvent,
    pub reason: CancellationReason,
}

/// Result of removing one synapse.
#[derive(Debug, Clone, PartialEq)]
pub struct SynapseRemovalReport {
    pub removed_synapse: SynapseId,
    pub cancelled_events: Vec<CancelledSynapticEvent>,
}

/// Result of removing one neuron and all incident synapses.
#[derive(Debug, Clone, PartialEq)]
pub struct NeuronRemovalReport {
    pub removed_neuron: NeuronId,
    pub removed_synapses: Vec<SynapseId>,
    pub cancelled_events: Vec<CancelledSynapticEvent>,
}

/// Queryable metadata for a live graph node.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NeuronSummary {
    pub id: NeuronId,
    pub in_degree: usize,
    pub out_degree: usize,
    pub last_spike_step: Option<SimStep>,
}

/// Deterministic graph and event-queue counters.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct GraphStats {
    pub neuron_count: usize,
    pub synapse_count: usize,
    pub pending_event_count: usize,
    pub max_in_degree: usize,
    pub max_out_degree: usize,
}

/// Typed graph, identity and event-scheduler failures.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphError {
    IdSpaceExhausted { entity: &'static str },
    StaleNeuronId(NeuronId),
    StaleSynapseId(SynapseId),
    DuplicateSynapse { source: NeuronId, target: NeuronId },
    DuplicateSynapseWeightUpdate(SynapseId),
    InvalidWeight,
    InvalidDelay,
    DuplicateSpikeEmission { source: NeuronId, step: SimStep },
    SpikeStepMismatch { expected: SimStep, actual: SimStep },
    StepOverflow,
    EventIdOverflow,
    OutOfOrderStep { expected: SimStep, actual: SimStep },
    DanglingEvent { event_id: u64 },
}

impl Display for GraphError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::IdSpaceExhausted { entity } => write!(formatter, "{entity} ID space exhausted"),
            Self::StaleNeuronId(id) => write!(formatter, "stale neuron ID: {id:?}"),
            Self::StaleSynapseId(id) => write!(formatter, "stale synapse ID: {id:?}"),
            Self::DuplicateSynapse { source, target } => {
                write!(
                    formatter,
                    "duplicate directed synapse {source:?} -> {target:?}"
                )
            }
            Self::DuplicateSynapseWeightUpdate(id) => {
                write!(formatter, "duplicate weight update for synapse {id:?}")
            }
            Self::InvalidWeight => {
                write!(formatter, "synapse weight must be finite and non-negative")
            }
            Self::InvalidDelay => write!(
                formatter,
                "synapse delay must be at least one simulation step"
            ),
            Self::DuplicateSpikeEmission { source, step } => {
                write!(
                    formatter,
                    "neuron {source:?} already emitted a spike at step {step:?}"
                )
            }
            Self::SpikeStepMismatch { expected, actual } => {
                write!(
                    formatter,
                    "spike step {actual:?} does not match current graph step {expected:?}"
                )
            }
            Self::StepOverflow => write!(formatter, "simulation step overflow"),
            Self::EventIdOverflow => write!(formatter, "event ID space exhausted"),
            Self::OutOfOrderStep { expected, actual } => {
                write!(
                    formatter,
                    "expected to drain step {expected:?}, received {actual:?}"
                )
            }
            Self::DanglingEvent { event_id } => {
                write!(
                    formatter,
                    "queued event {event_id} references a removed graph entity"
                )
            }
        }
    }
}

impl Error for GraphError {}
