//! Versioned graph snapshot DTOs. Live graph internals are never serialized directly.

use std::error::Error;
use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GraphSnapshotError {
    ActiveContinuation,
    InvalidAllocatorState(&'static str),
    DuplicateNeuron,
    DuplicateSynapse,
    DuplicateEdge,
    InvalidReference(&'static str),
    InvalidWeight,
    InvalidDelay,
    InvalidPendingEvent(u64),
    InvalidEventId,
    DuplicateEventId(u64),
    ResourceLimitExceeded(&'static str),
}

impl Display for GraphSnapshotError {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ActiveContinuation => write!(
                f,
                "cannot snapshot while an activation continuation is outstanding"
            ),
            Self::InvalidAllocatorState(reason) => {
                write!(f, "invalid ID allocator state: {reason}")
            }
            Self::DuplicateNeuron => write!(f, "snapshot contains a duplicate neuron ID"),
            Self::DuplicateSynapse => write!(f, "snapshot contains a duplicate synapse ID"),
            Self::DuplicateEdge => write!(f, "snapshot contains a duplicate directed edge"),
            Self::InvalidReference(reason) => {
                write!(f, "snapshot contains an invalid graph reference: {reason}")
            }
            Self::InvalidWeight => {
                write!(f, "snapshot synapse weight must be finite and non-negative")
            }
            Self::InvalidDelay => write!(f, "snapshot synapse delay must be greater than zero"),
            Self::InvalidPendingEvent(id) => write!(f, "snapshot pending event {id} is invalid"),
            Self::InvalidEventId => write!(f, "snapshot next event ID is invalid"),
            Self::DuplicateEventId(id) => {
                write!(f, "snapshot contains duplicate pending event ID {id}")
            }
            Self::ResourceLimitExceeded(name) => {
                write!(f, "snapshot resource limit exceeded: {name}")
            }
        }
    }
}

impl Error for GraphSnapshotError {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SparseGraphSnapshot {
    pub(crate) current_step: u64,
    pub(crate) next_event_id: u64,
    pub(crate) neurons: Vec<NeuronSnapshot>,
    pub(crate) synapses: Vec<SynapseSnapshot>,
    pub(crate) pending_events: Vec<PendingEventSnapshot>,
    pub(crate) neuron_allocator: SlotAllocatorSnapshot,
    pub(crate) synapse_allocator: SlotAllocatorSnapshot,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlotAllocatorSnapshot {
    pub(crate) slots: Vec<SlotSnapshot>,
    pub(crate) free: Vec<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SlotSnapshot {
    pub(crate) generation: u32,
    pub(crate) occupied: bool,
    pub(crate) retired: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct IdSnapshot {
    pub(crate) slot: u32,
    pub(crate) generation: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct NeuronSnapshot {
    pub(crate) id: IdSnapshot,
    pub(crate) last_spike_step: Option<u64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct SynapseSnapshot {
    pub(crate) id: IdSnapshot,
    pub(crate) source: IdSnapshot,
    pub(crate) target: IdSnapshot,
    pub(crate) polarity: SnapshotPolarity,
    pub(crate) weight_na: f64,
    pub(crate) delay_steps: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum SnapshotPolarity {
    Excitatory,
    Inhibitory,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct PendingEventSnapshot {
    pub(crate) event_id: u64,
    pub(crate) source: IdSnapshot,
    pub(crate) target: IdSnapshot,
    pub(crate) synapse_id: IdSnapshot,
    pub(crate) emitted_at_step: u64,
    pub(crate) delivery_step: u64,
    pub(crate) signed_current_na: f64,
}
