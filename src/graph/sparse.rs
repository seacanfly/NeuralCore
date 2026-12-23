//! Sparse directed graph and deterministic delayed spike-event scheduler.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::domain::{
    CancellationReason, CancelledSynapticEvent, DeliveredSynapticEvent, GraphError, GraphStats,
    NeuronId, NeuronRemovalReport, NeuronSummary, ScheduledSynapticEvent, SimStep, Synapse,
    SynapseId, SynapsePolarity, SynapseRemovalReport,
};

use super::ids::SlotAllocator;
use super::snapshot::{
    GraphSnapshotError, IdSnapshot, NeuronSnapshot, PendingEventSnapshot, SnapshotPolarity,
    SparseGraphSnapshot, SynapseSnapshot,
};

#[derive(Debug, Clone, Copy, Default)]
struct NeuronRecord {
    last_spike_step: Option<SimStep>,
}

/// Sparse graph metadata and event scheduler.
///
/// The graph deliberately does not own concrete neuron-model instances. The
/// host steps its models and submits emitted spikes using the completed step
/// index; this type schedules and returns deliveries for the host to route.
#[derive(Debug)]
pub struct SparseGraph {
    neuron_ids: SlotAllocator,
    synapse_ids: SlotAllocator,
    neurons: BTreeMap<NeuronId, NeuronRecord>,
    synapses: BTreeMap<SynapseId, Synapse>,
    outgoing: BTreeMap<NeuronId, BTreeSet<SynapseId>>,
    incoming: BTreeMap<NeuronId, BTreeSet<SynapseId>>,
    edge_index: BTreeMap<(NeuronId, NeuronId), SynapseId>,
    pending: BTreeMap<SimStep, Vec<ScheduledSynapticEvent>>,
    current_step: SimStep,
    next_event_id: u64,
    identity: Arc<u8>,
    mutation_revision: u128,
    active_continuations: Arc<AtomicUsize>,
}

impl Default for SparseGraph {
    fn default() -> Self {
        Self {
            neuron_ids: SlotAllocator::default(),
            synapse_ids: SlotAllocator::default(),
            neurons: BTreeMap::new(),
            synapses: BTreeMap::new(),
            outgoing: BTreeMap::new(),
            incoming: BTreeMap::new(),
            edge_index: BTreeMap::new(),
            pending: BTreeMap::new(),
            current_step: SimStep::ZERO,
            next_event_id: 1,
            identity: Arc::new(0),
            mutation_revision: 0,
            active_continuations: Arc::new(AtomicUsize::new(0)),
        }
    }
}

impl SparseGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn current_step(&self) -> SimStep {
        self.current_step
    }

    /// Opaque identity token used to bind in-memory activation continuations
    /// to the graph instance that created them.
    pub(crate) fn identity_token(&self) -> Arc<u8> {
        Arc::clone(&self.identity)
    }

    /// Clone graph state for an isolated plasticity transaction while keeping
    /// the same opaque graph identity and continuation lease counter.
    pub(crate) fn staged_clone(&self) -> Self {
        Self {
            neuron_ids: self.neuron_ids.clone(),
            synapse_ids: self.synapse_ids.clone(),
            neurons: self.neurons.clone(),
            synapses: self.synapses.clone(),
            outgoing: self.outgoing.clone(),
            incoming: self.incoming.clone(),
            edge_index: self.edge_index.clone(),
            pending: self.pending.clone(),
            current_step: self.current_step,
            next_event_id: self.next_event_id,
            identity: Arc::clone(&self.identity),
            mutation_revision: self.mutation_revision,
            active_continuations: Arc::clone(&self.active_continuations),
        }
    }

    /// O(1) monotonic revision of all externally observable graph mutations.
    /// Used to reject activation continuations after out-of-band graph changes.
    pub(crate) fn mutation_revision(&self) -> u128 {
        self.mutation_revision
    }

    fn mark_mutated(&mut self) {
        // A u128 revision cannot realistically wrap during the lifetime of a graph.
        self.mutation_revision = self.mutation_revision.wrapping_add(1);
    }

    /// Acquire an RAII lease for an outstanding in-memory activation continuation.
    /// Snapshot capture is forbidden while this counter is non-zero.
    pub(crate) fn acquire_continuation_lease(&self) -> ContinuationLease {
        ContinuationLease::new(Arc::clone(&self.active_continuations))
    }

    pub(crate) fn active_continuation_count(&self) -> usize {
        self.active_continuations.load(Ordering::Acquire)
    }
    /// Capture the authoritative graph state. Derived indexes are rebuilt on restore.
    pub(crate) fn snapshot(&self) -> Result<SparseGraphSnapshot, GraphSnapshotError> {
        if self.active_continuation_count() != 0 {
            return Err(GraphSnapshotError::ActiveContinuation);
        }

        let neurons = self
            .neurons
            .iter()
            .map(|(id, record)| NeuronSnapshot {
                id: IdSnapshot {
                    slot: id.slot(),
                    generation: id.generation(),
                },
                last_spike_step: record.last_spike_step.map(SimStep::value),
            })
            .collect();

        let synapses = self
            .synapses
            .values()
            .map(|synapse| SynapseSnapshot {
                id: IdSnapshot {
                    slot: synapse.id.slot(),
                    generation: synapse.id.generation(),
                },
                source: IdSnapshot {
                    slot: synapse.source.slot(),
                    generation: synapse.source.generation(),
                },
                target: IdSnapshot {
                    slot: synapse.target.slot(),
                    generation: synapse.target.generation(),
                },
                polarity: match synapse.polarity {
                    SynapsePolarity::Excitatory => SnapshotPolarity::Excitatory,
                    SynapsePolarity::Inhibitory => SnapshotPolarity::Inhibitory,
                },
                weight_na: synapse.weight_na,
                delay_steps: synapse.delay_steps,
            })
            .collect();

        let mut pending_events = Vec::with_capacity(self.pending_event_count());
        for events in self.pending.values() {
            for event in events {
                pending_events.push(PendingEventSnapshot {
                    event_id: event.event_id,
                    source: IdSnapshot {
                        slot: event.source.slot(),
                        generation: event.source.generation(),
                    },
                    target: IdSnapshot {
                        slot: event.target.slot(),
                        generation: event.target.generation(),
                    },
                    synapse_id: IdSnapshot {
                        slot: event.synapse_id.slot(),
                        generation: event.synapse_id.generation(),
                    },
                    emitted_at_step: event.emitted_at_step.value(),
                    delivery_step: event.delivery_step.value(),
                    signed_current_na: event.signed_current_na,
                });
            }
        }
        pending_events.sort_by_key(|event| (event.delivery_step, event.event_id));

        Ok(SparseGraphSnapshot {
            current_step: self.current_step.value(),
            next_event_id: self.next_event_id,
            neurons,
            synapses,
            pending_events,
            neuron_allocator: self.neuron_ids.snapshot(),
            synapse_allocator: self.synapse_ids.snapshot(),
        })
    }

    /// Restore a new graph from validated authoritative records.
    pub(crate) fn from_snapshot(snapshot: SparseGraphSnapshot) -> Result<Self, GraphSnapshotError> {
        let neuron_ids = SlotAllocator::from_snapshot(snapshot.neuron_allocator)?;
        let synapse_ids = SlotAllocator::from_snapshot(snapshot.synapse_allocator)?;
        let current_step = SimStep::new(snapshot.current_step);

        if snapshot.next_event_id == 0 {
            return Err(GraphSnapshotError::InvalidEventId);
        }
        if neuron_ids.occupied_count() != snapshot.neurons.len() {
            return Err(GraphSnapshotError::InvalidAllocatorState(
                "occupied neuron slots do not match neuron records",
            ));
        }
        if synapse_ids.occupied_count() != snapshot.synapses.len() {
            return Err(GraphSnapshotError::InvalidAllocatorState(
                "occupied synapse slots do not match synapse records",
            ));
        }

        let mut neurons = BTreeMap::new();
        let mut outgoing = BTreeMap::new();
        let mut incoming = BTreeMap::new();
        for neuron in snapshot.neurons {
            let id = NeuronId::new(neuron.id.slot, neuron.id.generation);
            if !neuron_ids.is_live(id.slot(), id.generation()) {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "neuron record does not match a live allocator slot",
                ));
            }
            let last_spike_step = neuron.last_spike_step.map(SimStep::new);
            if last_spike_step.is_some_and(|step| step > current_step) {
                return Err(GraphSnapshotError::InvalidReference(
                    "neuron last-spike step is after graph current step",
                ));
            }
            if neurons
                .insert(id, NeuronRecord { last_spike_step })
                .is_some()
            {
                return Err(GraphSnapshotError::DuplicateNeuron);
            }
            outgoing.insert(id, BTreeSet::new());
            incoming.insert(id, BTreeSet::new());
        }

        let mut synapses = BTreeMap::new();
        let mut edge_index = BTreeMap::new();
        for record in snapshot.synapses {
            let id = crate::domain::SynapseId::new(record.id.slot, record.id.generation);
            let source = NeuronId::new(record.source.slot, record.source.generation);
            let target = NeuronId::new(record.target.slot, record.target.generation);
            if !synapse_ids.is_live(id.slot(), id.generation()) {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "synapse record does not match a live allocator slot",
                ));
            }
            if !neurons.contains_key(&source) || !neurons.contains_key(&target) {
                return Err(GraphSnapshotError::InvalidReference(
                    "synapse endpoint does not reference a live neuron",
                ));
            }
            if !record.weight_na.is_finite() || record.weight_na < 0.0 {
                return Err(GraphSnapshotError::InvalidWeight);
            }
            if record.delay_steps == 0 {
                return Err(GraphSnapshotError::InvalidDelay);
            }
            let polarity = match record.polarity {
                SnapshotPolarity::Excitatory => SynapsePolarity::Excitatory,
                SnapshotPolarity::Inhibitory => SynapsePolarity::Inhibitory,
            };
            let synapse = Synapse {
                id,
                source,
                target,
                polarity,
                weight_na: record.weight_na,
                delay_steps: record.delay_steps,
            };
            if synapses.insert(id, synapse).is_some() {
                return Err(GraphSnapshotError::DuplicateSynapse);
            }
            if edge_index.insert((source, target), id).is_some() {
                return Err(GraphSnapshotError::DuplicateEdge);
            }
            outgoing.entry(source).or_default().insert(id);
            incoming.entry(target).or_default().insert(id);
        }

        let mut pending = BTreeMap::<SimStep, Vec<ScheduledSynapticEvent>>::new();
        let mut event_ids = BTreeSet::new();
        for record in snapshot.pending_events {
            if record.event_id == 0 || record.event_id >= snapshot.next_event_id {
                return Err(GraphSnapshotError::InvalidEventId);
            }
            if !event_ids.insert(record.event_id) {
                return Err(GraphSnapshotError::DuplicateEventId(record.event_id));
            }
            let source = NeuronId::new(record.source.slot, record.source.generation);
            let target = NeuronId::new(record.target.slot, record.target.generation);
            let synapse_id =
                crate::domain::SynapseId::new(record.synapse_id.slot, record.synapse_id.generation);
            let Some(synapse) = synapses.get(&synapse_id) else {
                return Err(GraphSnapshotError::InvalidPendingEvent(record.event_id));
            };
            if synapse.source != source || synapse.target != target {
                return Err(GraphSnapshotError::InvalidPendingEvent(record.event_id));
            }
            // A queued event captures the synapse current at emission time.
            // The live synapse may have been updated since then, so only validate
            // that the persisted event payload is finite; do not compare it with
            // the synapse's current weight or polarity.
            if !record.signed_current_na.is_finite() {
                return Err(GraphSnapshotError::InvalidPendingEvent(record.event_id));
            }
            let emitted_at_step = SimStep::new(record.emitted_at_step);
            let delivery_step = SimStep::new(record.delivery_step);
            let source_last_spike = neurons
                .get(&source)
                .and_then(|neuron| neuron.last_spike_step);
            if source_last_spike.is_none_or(|last_spike| last_spike < emitted_at_step) {
                return Err(GraphSnapshotError::InvalidPendingEvent(record.event_id));
            }
            // Delivery time is also captured when the event is scheduled.
            // A later synapse delay update must not rewrite an already queued event.
            if record.emitted_at_step > snapshot.current_step
                || record.delivery_step <= snapshot.current_step
            {
                return Err(GraphSnapshotError::InvalidPendingEvent(record.event_id));
            }
            pending
                .entry(delivery_step)
                .or_default()
                .push(ScheduledSynapticEvent {
                    event_id: record.event_id,
                    source,
                    target,
                    synapse_id,
                    emitted_at_step,
                    delivery_step,
                    signed_current_na: record.signed_current_na,
                });
        }
        for events in pending.values_mut() {
            events.sort_by_key(|event| event.event_id);
        }

        Ok(Self {
            neuron_ids,
            synapse_ids,
            neurons,
            synapses,
            outgoing,
            incoming,
            edge_index,
            pending,
            current_step,
            next_event_id: snapshot.next_event_id,
            identity: Arc::new(0),
            mutation_revision: 0,
            active_continuations: Arc::new(AtomicUsize::new(0)),
        })
    }

    pub fn add_neuron(&mut self) -> Result<NeuronId, GraphError> {
        let (slot, generation) = self
            .neuron_ids
            .allocate()
            .ok_or(GraphError::IdSpaceExhausted { entity: "neuron" })?;
        let id = NeuronId::new(slot, generation);
        self.neurons.insert(id, NeuronRecord::default());
        self.outgoing.insert(id, BTreeSet::new());
        self.incoming.insert(id, BTreeSet::new());
        self.mark_mutated();
        Ok(id)
    }

    pub fn query_neuron(&self, id: NeuronId) -> Result<NeuronSummary, GraphError> {
        let record = self.neurons.get(&id).ok_or(GraphError::StaleNeuronId(id))?;
        Ok(NeuronSummary {
            id,
            in_degree: self.incoming.get(&id).map_or(0, BTreeSet::len),
            out_degree: self.outgoing.get(&id).map_or(0, BTreeSet::len),
            last_spike_step: record.last_spike_step,
        })
    }

    pub fn remove_neuron(&mut self, id: NeuronId) -> Result<NeuronRemovalReport, GraphError> {
        if !self.neurons.contains_key(&id) {
            return Err(GraphError::StaleNeuronId(id));
        }

        let mut incident = BTreeSet::new();
        if let Some(outgoing) = self.outgoing.get(&id) {
            incident.extend(outgoing.iter().copied());
        }
        if let Some(incoming) = self.incoming.get(&id) {
            incident.extend(incoming.iter().copied());
        }

        let mut removed_synapses = Vec::with_capacity(incident.len());
        let mut cancelled_events = Vec::new();
        for synapse_id in incident {
            let cancelled =
                self.remove_synapse_inner(synapse_id, CancellationReason::NeuronRemoved)?;
            removed_synapses.push(synapse_id);
            cancelled_events.extend(cancelled);
        }

        self.neurons.remove(&id);
        self.outgoing.remove(&id);
        self.incoming.remove(&id);
        let released = self.neuron_ids.release(id.slot(), id.generation());
        debug_assert!(released, "live neuron ID must be releasable");
        cancelled_events.sort_by_key(|event| event.event.event_id);
        self.mark_mutated();

        Ok(NeuronRemovalReport {
            removed_neuron: id,
            removed_synapses,
            cancelled_events,
        })
    }

    pub fn add_synapse(
        &mut self,
        source: NeuronId,
        target: NeuronId,
        polarity: SynapsePolarity,
        weight_na: f64,
        delay_steps: u32,
    ) -> Result<SynapseId, GraphError> {
        self.ensure_neuron(source)?;
        self.ensure_neuron(target)?;
        validate_weight(weight_na)?;
        validate_delay(delay_steps)?;

        if self.edge_index.contains_key(&(source, target)) {
            return Err(GraphError::DuplicateSynapse { source, target });
        }

        let (slot, generation) = self
            .synapse_ids
            .allocate()
            .ok_or(GraphError::IdSpaceExhausted { entity: "synapse" })?;
        let id = SynapseId::new(slot, generation);
        let synapse = Synapse {
            id,
            source,
            target,
            polarity,
            weight_na,
            delay_steps,
        };

        self.synapses.insert(id, synapse);
        self.edge_index.insert((source, target), id);
        self.outgoing.entry(source).or_default().insert(id);
        self.incoming.entry(target).or_default().insert(id);
        self.mark_mutated();
        Ok(id)
    }

    pub fn update_synapse(
        &mut self,
        id: SynapseId,
        polarity: SynapsePolarity,
        weight_na: f64,
        delay_steps: u32,
    ) -> Result<Synapse, GraphError> {
        validate_weight(weight_na)?;
        validate_delay(delay_steps)?;
        let synapse = self
            .synapses
            .get_mut(&id)
            .ok_or(GraphError::StaleSynapseId(id))?;
        synapse.polarity = polarity;
        synapse.weight_na = weight_na;
        synapse.delay_steps = delay_steps;
        let updated = *synapse;
        self.mark_mutated();
        Ok(updated)
    }

    /// Return all live synapses in stable generation-safe ID order.
    pub(crate) fn all_synapses(&self) -> Vec<Synapse> {
        self.synapses.values().copied().collect()
    }

    /// Atomically update only synapse weight magnitudes.
    ///
    /// Every ID, duplicate and value is validated before any mutation. A
    /// batch that changes one or more weights advances the mutation revision once;
    /// an all-no-op batch does not advance it.
    pub(crate) fn update_synapse_weights_atomic(
        &mut self,
        updates: &[(SynapseId, f64)],
    ) -> Result<(), GraphError> {
        let mut seen = BTreeSet::new();
        for (id, weight_na) in updates {
            if !seen.insert(*id) {
                return Err(GraphError::DuplicateSynapseWeightUpdate(*id));
            }
            validate_weight(*weight_na)?;
            if !self.synapses.contains_key(id) {
                return Err(GraphError::StaleSynapseId(*id));
            }
        }

        if updates.is_empty() {
            return Ok(());
        }

        let mut changed = false;
        for (id, weight_na) in updates {
            if let Some(synapse) = self.synapses.get_mut(id)
                && synapse.weight_na != *weight_na
            {
                synapse.weight_na = *weight_na;
                changed = true;
            }
        }
        if changed {
            self.mark_mutated();
        }
        Ok(())
    }

    pub fn synapse(&self, id: SynapseId) -> Result<Synapse, GraphError> {
        self.synapses
            .get(&id)
            .copied()
            .ok_or(GraphError::StaleSynapseId(id))
    }

    pub fn outgoing_synapses(&self, id: NeuronId) -> Result<Vec<Synapse>, GraphError> {
        self.ensure_neuron(id)?;
        Ok(self
            .outgoing
            .get(&id)
            .into_iter()
            .flatten()
            .filter_map(|synapse_id| self.synapses.get(synapse_id).copied())
            .collect())
    }

    pub fn incoming_synapses(&self, id: NeuronId) -> Result<Vec<Synapse>, GraphError> {
        self.ensure_neuron(id)?;
        Ok(self
            .incoming
            .get(&id)
            .into_iter()
            .flatten()
            .filter_map(|synapse_id| self.synapses.get(synapse_id).copied())
            .collect())
    }

    pub fn remove_synapse(&mut self, id: SynapseId) -> Result<SynapseRemovalReport, GraphError> {
        let cancelled_events = self.remove_synapse_inner(id, CancellationReason::SynapseRemoved)?;
        Ok(SynapseRemovalReport {
            removed_synapse: id,
            cancelled_events,
        })
    }

    /// Schedule one source spike across all outgoing synapses atomically.
    ///
    /// The emitted step must equal the scheduler's current completed step.
    /// A source may emit at most once per completed step. If any delivery-step
    /// or event-ID arithmetic overflows, no event is enqueued and the source
    /// emission marker remains unchanged.
    pub fn schedule_spike(
        &mut self,
        source: NeuronId,
        emitted_at_step: SimStep,
    ) -> Result<Vec<ScheduledSynapticEvent>, GraphError> {
        self.ensure_neuron(source)?;
        if emitted_at_step != self.current_step {
            return Err(GraphError::SpikeStepMismatch {
                expected: self.current_step,
                actual: emitted_at_step,
            });
        }

        let record = self
            .neurons
            .get(&source)
            .ok_or(GraphError::StaleNeuronId(source))?;
        if record.last_spike_step == Some(emitted_at_step) {
            return Err(GraphError::DuplicateSpikeEmission {
                source,
                step: emitted_at_step,
            });
        }

        let outgoing_ids: Vec<_> = self
            .outgoing
            .get(&source)
            .into_iter()
            .flatten()
            .copied()
            .collect();
        let count = u64::try_from(outgoing_ids.len()).map_err(|_| GraphError::EventIdOverflow)?;
        let next_event_id = self
            .next_event_id
            .checked_add(count)
            .ok_or(GraphError::EventIdOverflow)?;

        let mut scheduled = Vec::with_capacity(outgoing_ids.len());
        for (offset, synapse_id) in outgoing_ids.iter().copied().enumerate() {
            let synapse = self
                .synapses
                .get(&synapse_id)
                .copied()
                .ok_or(GraphError::StaleSynapseId(synapse_id))?;
            let delivery_step = emitted_at_step
                .checked_add(synapse.delay_steps)
                .ok_or(GraphError::StepOverflow)?;
            let offset = u64::try_from(offset).map_err(|_| GraphError::EventIdOverflow)?;
            let event_id = self
                .next_event_id
                .checked_add(offset)
                .ok_or(GraphError::EventIdOverflow)?;
            scheduled.push(ScheduledSynapticEvent {
                event_id,
                source,
                target: synapse.target,
                synapse_id,
                emitted_at_step,
                delivery_step,
                signed_current_na: synapse.signed_current_na(),
            });
        }

        for event in &scheduled {
            self.pending
                .entry(event.delivery_step)
                .or_default()
                .push(*event);
        }
        if let Some(record) = self.neurons.get_mut(&source) {
            record.last_spike_step = Some(emitted_at_step);
        }
        self.next_event_id = next_event_id;
        self.mark_mutated();
        Ok(scheduled)
    }

    /// Drain exactly the next simulation step, returning all due events in
    /// deterministic target/source/synapse/event order.
    pub fn drain_due(&mut self, step: SimStep) -> Result<Vec<DeliveredSynapticEvent>, GraphError> {
        let expected = self
            .current_step
            .checked_next()
            .ok_or(GraphError::StepOverflow)?;
        if step != expected {
            return Err(GraphError::OutOfOrderStep {
                expected,
                actual: step,
            });
        }

        if let Some(events) = self.pending.get(&step) {
            for event in events {
                let synapse_matches = self.synapses.get(&event.synapse_id).is_some_and(|synapse| {
                    synapse.source == event.source && synapse.target == event.target
                });
                if !self.neurons.contains_key(&event.source)
                    || !self.neurons.contains_key(&event.target)
                    || !synapse_matches
                {
                    return Err(GraphError::DanglingEvent {
                        event_id: event.event_id,
                    });
                }
            }
        }

        let mut due = self.pending.remove(&step).unwrap_or_default();
        due.sort_by_key(|event| (event.target, event.source, event.synapse_id, event.event_id));
        self.current_step = step;
        self.mark_mutated();

        Ok(due
            .into_iter()
            .map(|event| DeliveredSynapticEvent {
                event_id: event.event_id,
                source: event.source,
                target: event.target,
                synapse_id: event.synapse_id,
                emitted_at_step: event.emitted_at_step,
                delivery_step: event.delivery_step,
                delivered_at_step: step,
                signed_current_na: event.signed_current_na,
            })
            .collect())
    }

    /// Return a complete graph snapshot. Computing maximum degrees scans the
    /// node adjacency maps, so this is not a hot-path query for sparse traversal.
    pub fn stats(&self) -> GraphStats {
        GraphStats {
            neuron_count: self.neurons.len(),
            synapse_count: self.synapses.len(),
            pending_event_count: self.pending_event_count(),
            max_in_degree: self.incoming.values().map(BTreeSet::len).max().unwrap_or(0),
            max_out_degree: self.outgoing.values().map(BTreeSet::len).max().unwrap_or(0),
        }
    }

    /// O(1) event-queue presence check for active-frontier execution.
    pub(crate) fn has_pending_events(&self) -> bool {
        !self.pending.is_empty()
    }

    /// Count queued events without scanning graph nodes or adjacency maps.
    pub(crate) fn pending_event_count(&self) -> usize {
        self.pending.values().map(Vec::len).sum()
    }

    pub(crate) fn snapshot_counts(&self) -> (usize, usize, usize, usize, usize) {
        (
            self.neurons.len(),
            self.synapses.len(),
            self.pending_event_count(),
            self.neuron_ids.slot_count(),
            self.synapse_ids.slot_count(),
        )
    }

    fn ensure_neuron(&self, id: NeuronId) -> Result<(), GraphError> {
        if self.neurons.contains_key(&id) {
            Ok(())
        } else {
            Err(GraphError::StaleNeuronId(id))
        }
    }

    fn remove_synapse_inner(
        &mut self,
        id: SynapseId,
        reason: CancellationReason,
    ) -> Result<Vec<CancelledSynapticEvent>, GraphError> {
        let synapse = self
            .synapses
            .remove(&id)
            .ok_or(GraphError::StaleSynapseId(id))?;
        self.edge_index.remove(&(synapse.source, synapse.target));
        if let Some(outgoing) = self.outgoing.get_mut(&synapse.source) {
            outgoing.remove(&id);
        }
        if let Some(incoming) = self.incoming.get_mut(&synapse.target) {
            incoming.remove(&id);
        }
        let released = self.synapse_ids.release(id.slot(), id.generation());
        debug_assert!(released, "live synapse ID must be releasable");

        let mut cancelled = Vec::new();
        self.pending.retain(|_, events| {
            events.retain(|event| {
                if event.synapse_id == id {
                    cancelled.push(CancelledSynapticEvent {
                        event: *event,
                        reason,
                    });
                    false
                } else {
                    true
                }
            });
            !events.is_empty()
        });
        cancelled.sort_by_key(|event| event.event.event_id);
        self.mark_mutated();
        Ok(cancelled)
    }

    #[cfg(test)]
    fn set_next_event_id_for_test(&mut self, next_event_id: u64) {
        self.next_event_id = next_event_id;
    }

    #[cfg(test)]
    fn set_current_step_for_test(&mut self, step: SimStep) {
        self.current_step = step;
    }
}

fn validate_weight(weight_na: f64) -> Result<(), GraphError> {
    if weight_na.is_finite() && weight_na >= 0.0 {
        Ok(())
    } else {
        Err(GraphError::InvalidWeight)
    }
}

fn validate_delay(delay_steps: u32) -> Result<(), GraphError> {
    if delay_steps > 0 {
        Ok(())
    } else {
        Err(GraphError::InvalidDelay)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pending_event_helpers_track_schedule_drain_and_cancellation() {
        let mut graph = SparseGraph::new();
        let source = graph.add_neuron().expect("source");
        let target = graph.add_neuron().expect("target");
        let synapse = graph
            .add_synapse(source, target, SynapsePolarity::Excitatory, 0.5, 1)
            .expect("synapse");

        assert!(!graph.has_pending_events());
        assert_eq!(graph.pending_event_count(), 0);
        graph
            .schedule_spike(source, SimStep::ZERO)
            .expect("schedule");
        assert!(graph.has_pending_events());
        assert_eq!(graph.pending_event_count(), 1);
        assert_eq!(graph.stats().pending_event_count, 1);

        graph.drain_due(SimStep::new(1)).expect("drain");
        assert!(!graph.has_pending_events());
        assert_eq!(graph.pending_event_count(), 0);

        graph
            .schedule_spike(source, SimStep::new(1))
            .expect("schedule again");
        assert!(graph.has_pending_events());
        assert_eq!(
            graph
                .remove_synapse(synapse)
                .expect("remove")
                .cancelled_events
                .len(),
            1
        );
        assert!(!graph.has_pending_events());
        assert_eq!(graph.pending_event_count(), 0);
    }

    #[test]
    fn event_id_overflow_does_not_partially_schedule_fan_out() {
        let mut graph = SparseGraph::new();
        let source = graph.add_neuron().expect("source");
        let first = graph.add_neuron().expect("first target");
        let second = graph.add_neuron().expect("second target");
        graph
            .add_synapse(source, first, SynapsePolarity::Excitatory, 0.5, 1)
            .expect("first edge");
        graph
            .add_synapse(source, second, SynapsePolarity::Inhibitory, 0.25, 1)
            .expect("second edge");
        graph.set_next_event_id_for_test(u64::MAX);

        assert_eq!(
            graph.schedule_spike(source, SimStep::ZERO),
            Err(GraphError::EventIdOverflow)
        );
        assert_eq!(graph.stats().pending_event_count, 0);
        assert_eq!(
            graph.query_neuron(source).expect("source").last_spike_step,
            None
        );
    }

    #[test]
    fn delivery_step_overflow_does_not_partially_schedule_fan_out() {
        let mut graph = SparseGraph::new();
        let source = graph.add_neuron().expect("source");
        let first_target = graph.add_neuron().expect("first target");
        let second_target = graph.add_neuron().expect("second target");
        graph
            .add_synapse(source, first_target, SynapsePolarity::Excitatory, 0.5, 1)
            .expect("first edge");
        graph
            .add_synapse(source, second_target, SynapsePolarity::Inhibitory, 0.25, 2)
            .expect("second edge");
        graph.set_current_step_for_test(SimStep::new(u64::MAX - 1));

        assert_eq!(
            graph.schedule_spike(source, SimStep::new(u64::MAX - 1)),
            Err(GraphError::StepOverflow)
        );
        assert_eq!(graph.stats().pending_event_count, 0);
        assert_eq!(
            graph.query_neuron(source).expect("source").last_spike_step,
            None
        );
    }
}

/// RAII marker that prevents persistence snapshots while an activation
/// continuation is outstanding. Dropping the continuation releases the lease.
#[derive(Debug)]
pub(crate) struct ContinuationLease {
    active: Arc<AtomicUsize>,
}

impl ContinuationLease {
    fn new(active: Arc<AtomicUsize>) -> Self {
        active.fetch_add(1, Ordering::AcqRel);
        Self { active }
    }
}

impl Drop for ContinuationLease {
    fn drop(&mut self) {
        self.active.fetch_sub(1, Ordering::AcqRel);
    }
}

#[cfg(test)]
mod snapshot_tests {
    use super::super::snapshot::{SlotAllocatorSnapshot, SlotSnapshot};
    use super::*;
    use crate::contracts::NeuronModel;
    use crate::domain::{CoreConfig, LifParameters, NeuronState};
    use crate::neuron::LifNeuron;
    use crate::persistence::{SnapshotCodec, SnapshotLimits};
    use sha2::{Digest, Sha256};

    #[test]
    fn graph_snapshot_rejects_stale_synapse_endpoint_and_invalid_weight() {
        let mut graph = SparseGraph::new();
        let source = graph.add_neuron().unwrap();
        let target = graph.add_neuron().unwrap();
        graph
            .add_synapse(source, target, SynapsePolarity::Excitatory, 0.5, 1)
            .unwrap();

        let mut stale_endpoint = graph.snapshot().unwrap();
        stale_endpoint.synapses[0].target.slot = u32::MAX;
        assert!(matches!(
            SparseGraph::from_snapshot(stale_endpoint),
            Err(GraphSnapshotError::InvalidReference(_))
        ));

        let mut invalid_weight = graph.snapshot().unwrap();
        invalid_weight.synapses[0].weight_na = f64::NAN;
        assert!(matches!(
            SparseGraph::from_snapshot(invalid_weight),
            Err(GraphSnapshotError::InvalidWeight)
        ));
    }

    #[test]
    fn graph_snapshot_rejects_duplicate_ids_edges_events_and_invalid_pending_values() {
        let mut graph = SparseGraph::new();
        let source = graph.add_neuron().unwrap();
        let middle = graph.add_neuron().unwrap();
        let target = graph.add_neuron().unwrap();
        graph
            .add_synapse(source, middle, SynapsePolarity::Excitatory, 0.5, 2)
            .unwrap();
        graph
            .add_synapse(middle, target, SynapsePolarity::Inhibitory, 0.25, 3)
            .unwrap();
        graph.schedule_spike(source, SimStep::ZERO).unwrap();
        graph.schedule_spike(middle, SimStep::ZERO).unwrap();
        let baseline = graph.snapshot().unwrap();
        assert_eq!(baseline.neurons.len(), 3);
        assert_eq!(baseline.synapses.len(), 2);
        assert_eq!(baseline.pending_events.len(), 2);

        let mut duplicate_neuron = baseline.clone();
        duplicate_neuron.neurons[1].id = duplicate_neuron.neurons[0].id;
        assert!(matches!(
            SparseGraph::from_snapshot(duplicate_neuron),
            Err(GraphSnapshotError::DuplicateNeuron)
        ));

        let mut duplicate_synapse = baseline.clone();
        duplicate_synapse.synapses[1].id = duplicate_synapse.synapses[0].id;
        assert!(matches!(
            SparseGraph::from_snapshot(duplicate_synapse),
            Err(GraphSnapshotError::DuplicateSynapse)
        ));

        let mut duplicate_edge = baseline.clone();
        duplicate_edge.synapses[1].source = duplicate_edge.synapses[0].source;
        duplicate_edge.synapses[1].target = duplicate_edge.synapses[0].target;
        assert!(matches!(
            SparseGraph::from_snapshot(duplicate_edge),
            Err(GraphSnapshotError::DuplicateEdge)
        ));

        let mut duplicate_event = baseline.clone();
        duplicate_event.pending_events[1].event_id = duplicate_event.pending_events[0].event_id;
        assert!(matches!(
            SparseGraph::from_snapshot(duplicate_event),
            Err(GraphSnapshotError::DuplicateEventId(_))
        ));

        let mut invalid_delay = baseline.clone();
        invalid_delay.synapses[0].delay_steps = 0;
        assert!(matches!(
            SparseGraph::from_snapshot(invalid_delay),
            Err(GraphSnapshotError::InvalidDelay)
        ));

        let mut invalid_pending_reference = baseline.clone();
        invalid_pending_reference.pending_events[0].target =
            invalid_pending_reference.neurons[2].id;
        assert!(matches!(
            SparseGraph::from_snapshot(invalid_pending_reference),
            Err(GraphSnapshotError::InvalidPendingEvent(_))
        ));

        let mut invalid_delivery_order = baseline.clone();
        invalid_delivery_order.pending_events[0].delivery_step =
            invalid_delivery_order.current_step;
        assert!(matches!(
            SparseGraph::from_snapshot(invalid_delivery_order),
            Err(GraphSnapshotError::InvalidPendingEvent(_))
        ));

        let mut invalid_event_id = baseline.clone();
        invalid_event_id.pending_events[0].event_id = 0;
        assert!(matches!(
            SparseGraph::from_snapshot(invalid_event_id),
            Err(GraphSnapshotError::InvalidEventId)
        ));

        let mut invalid_pending_value = baseline;
        invalid_pending_value.pending_events[0].signed_current_na = f64::NAN;
        assert!(matches!(
            SparseGraph::from_snapshot(invalid_pending_value),
            Err(GraphSnapshotError::InvalidPendingEvent(_))
        ));
    }

    #[test]
    fn canonical_m05_snap_001_fixture_round_trips_with_frozen_digest() {
        let neuron_0 = IdSnapshot {
            slot: 0,
            generation: 1,
        };
        let neuron_2 = IdSnapshot {
            slot: 2,
            generation: 3,
        };
        let neuron_4 = IdSnapshot {
            slot: 4,
            generation: 2,
        };
        let synapse_0 = IdSnapshot {
            slot: 0,
            generation: 1,
        };
        let synapse_2 = IdSnapshot {
            slot: 2,
            generation: 2,
        };
        let graph_snapshot = SparseGraphSnapshot {
            current_step: 5,
            next_event_id: 16,
            neurons: vec![
                NeuronSnapshot {
                    id: neuron_0,
                    last_spike_step: Some(4),
                },
                NeuronSnapshot {
                    id: neuron_2,
                    last_spike_step: Some(4),
                },
                NeuronSnapshot {
                    id: neuron_4,
                    last_spike_step: None,
                },
            ],
            synapses: vec![
                SynapseSnapshot {
                    id: synapse_0,
                    source: neuron_0,
                    target: neuron_2,
                    polarity: SnapshotPolarity::Excitatory,
                    weight_na: 0.75,
                    delay_steps: 2,
                },
                SynapseSnapshot {
                    id: synapse_2,
                    source: neuron_2,
                    target: neuron_4,
                    polarity: SnapshotPolarity::Inhibitory,
                    weight_na: 0.25,
                    delay_steps: 4,
                },
            ],
            pending_events: vec![
                PendingEventSnapshot {
                    event_id: 12,
                    source: neuron_0,
                    target: neuron_2,
                    synapse_id: synapse_0,
                    emitted_at_step: 4,
                    delivery_step: 6,
                    signed_current_na: 0.75,
                },
                PendingEventSnapshot {
                    event_id: 15,
                    source: neuron_2,
                    target: neuron_4,
                    synapse_id: synapse_2,
                    emitted_at_step: 4,
                    delivery_step: 8,
                    signed_current_na: -0.25,
                },
            ],
            neuron_allocator: SlotAllocatorSnapshot {
                slots: vec![
                    SlotSnapshot {
                        generation: 1,
                        occupied: true,
                        retired: false,
                    },
                    SlotSnapshot {
                        generation: 2,
                        occupied: false,
                        retired: false,
                    },
                    SlotSnapshot {
                        generation: 3,
                        occupied: true,
                        retired: false,
                    },
                    SlotSnapshot {
                        generation: u32::MAX,
                        occupied: false,
                        retired: true,
                    },
                    SlotSnapshot {
                        generation: 2,
                        occupied: true,
                        retired: false,
                    },
                ],
                free: vec![1],
            },
            synapse_allocator: SlotAllocatorSnapshot {
                slots: vec![
                    SlotSnapshot {
                        generation: 1,
                        occupied: true,
                        retired: false,
                    },
                    SlotSnapshot {
                        generation: 2,
                        occupied: false,
                        retired: false,
                    },
                    SlotSnapshot {
                        generation: 2,
                        occupied: true,
                        retired: false,
                    },
                ],
                free: vec![1],
            },
        };
        let graph = SparseGraph::from_snapshot(graph_snapshot).unwrap();
        let parameters = LifParameters {
            dt_ms: 0.1,
            tau_m_ms: 20.0,
            resting_potential_mv: -65.0,
            reset_potential_mv: -70.0,
            threshold_potential_mv: -50.0,
            membrane_resistance_mohm: 100.0,
            refractory_period_ms: 2.0,
        };
        let lif_neurons = BTreeMap::from([
            (
                NeuronId::new(0, 1),
                LifNeuron::from_snapshot_state(
                    parameters,
                    NeuronState {
                        membrane_potential_mv: -62.0,
                        simulation_time_ms: 5.0,
                        refractory_until_ms: None,
                        spike_count: 3,
                    },
                )
                .unwrap(),
            ),
            (
                NeuronId::new(2, 3),
                LifNeuron::from_snapshot_state(
                    parameters,
                    NeuronState {
                        membrane_potential_mv: -70.0,
                        simulation_time_ms: 5.0,
                        refractory_until_ms: Some(5.5),
                        spike_count: 2,
                    },
                )
                .unwrap(),
            ),
            (
                NeuronId::new(4, 2),
                LifNeuron::from_snapshot_state(
                    parameters,
                    NeuronState {
                        membrane_potential_mv: -65.0,
                        simulation_time_ms: 5.0,
                        refractory_until_ms: None,
                        spike_count: 0,
                    },
                )
                .unwrap(),
            ),
        ]);
        let config = CoreConfig::new("m05-roundtrip").unwrap();
        let encoded = SnapshotCodec::encode(&config, &graph, &lif_neurons, 42).unwrap();
        let encoded_again = SnapshotCodec::encode(&config, &graph, &lif_neurons, 42).unwrap();
        assert_eq!(encoded, encoded_again);

        let payload_length = u64::from_le_bytes(encoded[22..30].try_into().unwrap());
        assert_eq!(payload_length as usize, encoded.len() - 62);
        let digest = encoded[30..62]
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();

        let mut restored = SnapshotCodec::decode(&encoded).unwrap();
        assert_eq!(restored.generation, 42);
        assert_eq!(restored.graph.current_step(), SimStep::new(5));
        assert_eq!(restored.graph.stats().neuron_count, 3);
        assert_eq!(restored.graph.stats().synapse_count, 2);
        assert_eq!(restored.graph.stats().pending_event_count, 2);
        assert_eq!(restored.graph.snapshot().unwrap().next_event_id, 16);
        assert!(!Arc::ptr_eq(
            &graph.identity_token(),
            &restored.graph.identity_token()
        ));
        assert_eq!(restored.graph.mutation_revision(), 0);

        for (id, expected_state) in [
            (
                NeuronId::new(0, 1),
                NeuronState {
                    membrane_potential_mv: -62.0,
                    simulation_time_ms: 5.0,
                    refractory_until_ms: None,
                    spike_count: 3,
                },
            ),
            (
                NeuronId::new(2, 3),
                NeuronState {
                    membrane_potential_mv: -70.0,
                    simulation_time_ms: 5.0,
                    refractory_until_ms: Some(5.5),
                    spike_count: 2,
                },
            ),
            (
                NeuronId::new(4, 2),
                NeuronState {
                    membrane_potential_mv: -65.0,
                    simulation_time_ms: 5.0,
                    refractory_until_ms: None,
                    spike_count: 0,
                },
            ),
        ] {
            let model = restored.lif_neurons.get(&id).unwrap();
            assert_eq!(model.parameters(), parameters);
            assert_eq!(model.state(), expected_state);
        }

        let first_reused_neuron = restored.graph.add_neuron().unwrap();
        assert_eq!(
            (first_reused_neuron.slot(), first_reused_neuron.generation()),
            (1, 2)
        );
        let next_neuron = restored.graph.add_neuron().unwrap();
        assert_eq!((next_neuron.slot(), next_neuron.generation()), (5, 1));
        let reused_synapse = restored
            .graph
            .add_synapse(
                NeuronId::new(0, 1),
                NeuronId::new(4, 2),
                SynapsePolarity::Excitatory,
                0.5,
                1,
            )
            .unwrap();
        assert_eq!((reused_synapse.slot(), reused_synapse.generation()), (1, 2));

        let step_six = restored.graph.drain_due(SimStep::new(6)).unwrap();
        assert_eq!(
            step_six
                .iter()
                .map(|event| event.event_id)
                .collect::<Vec<_>>(),
            vec![12]
        );
        assert_eq!(step_six[0].signed_current_na, 0.75);
        assert!(
            restored
                .graph
                .drain_due(SimStep::new(7))
                .unwrap()
                .is_empty()
        );
        let step_eight = restored.graph.drain_due(SimStep::new(8)).unwrap();
        assert_eq!(
            step_eight
                .iter()
                .map(|event| event.event_id)
                .collect::<Vec<_>>(),
            vec![15]
        );
        assert_eq!(step_eight[0].signed_current_na, -0.25);

        assert_eq!(encoded.len(), 2_722);
        assert_eq!(
            format!("{digest}:{payload_length}"),
            "ff643344ae9ac49ac345b0e224512045959fd73fe1376b1945103b1467e4108d:2660"
        );
        assert_eq!(
            format!("{:x}", Sha256::digest(&encoded)),
            "5c659fe431a1b8bcf4fdc4751fabc032a1b5ae504a2acdb0aafc681856355db4"
        );

        let encoded_v2 = SnapshotCodec::encode_current(&config, &graph, &lif_neurons, 42).unwrap();
        let v2_payload_length = u64::from_le_bytes(encoded_v2[22..30].try_into().unwrap());
        let v2_payload_digest = format!("{:x}", Sha256::digest(&encoded_v2[62..]));
        assert_eq!(u16::from_le_bytes([encoded_v2[12], encoded_v2[13]]), 2);
        assert_eq!(encoded_v2.len(), 2_838);
        assert_eq!(v2_payload_length, 2_776);
        assert_eq!(
            v2_payload_digest,
            "1a1fb91737f7a3d45f3efdac1b27c1c5174a977885f6c1c47fee214aba7eed74"
        );
        assert_eq!(
            format!("{:x}", Sha256::digest(&encoded_v2)),
            "0be0db4e3c958e17fa513ee7de01d61e6e46e48492a88e471474db90f9cb3afb"
        );

        let migrated =
            SnapshotCodec::migrate_to_current(&encoded, SnapshotLimits::default()).unwrap();
        assert_eq!(migrated.report.source_schema, 1);
        assert_eq!(migrated.report.target_schema, 2);
        assert_eq!(
            migrated.report.applied_migrations,
            vec!["m05-003-v1-to-v2".to_owned()]
        );
        assert_eq!(
            migrated.bytes, encoded_v2,
            "v1 migration must reproduce the exact frozen v2 envelope"
        );
    }

    #[test]
    fn restored_graph_has_new_identity_and_zero_mutation_revision() {
        let mut graph = SparseGraph::new();
        let neuron = graph.add_neuron().unwrap();
        let snapshot = graph.snapshot().unwrap();
        let restored = SparseGraph::from_snapshot(snapshot).unwrap();

        assert!(!Arc::ptr_eq(
            &graph.identity_token(),
            &restored.identity_token()
        ));
        assert_eq!(restored.mutation_revision(), 0);
        assert!(restored.query_neuron(neuron).is_ok());
    }
    #[test]
    fn atomic_weight_batch_validates_every_entry_before_mutation() {
        let mut graph = SparseGraph::new();
        let source = graph.add_neuron().unwrap();
        let middle = graph.add_neuron().unwrap();
        let target = graph.add_neuron().unwrap();
        let live = graph
            .add_synapse(source, middle, SynapsePolarity::Excitatory, 1.0, 2)
            .unwrap();
        let removed = graph
            .add_synapse(middle, target, SynapsePolarity::Inhibitory, 0.5, 3)
            .unwrap();
        graph.remove_synapse(removed).unwrap();

        let revision_before_failure = graph.mutation_revision();
        assert_eq!(
            graph.update_synapse_weights_atomic(&[(live, 0.75), (removed, 0.25)]),
            Err(GraphError::StaleSynapseId(removed))
        );
        assert_eq!(graph.synapse(live).unwrap().weight_na, 1.0);
        assert_eq!(graph.mutation_revision(), revision_before_failure);

        assert_eq!(
            graph.update_synapse_weights_atomic(&[(live, 0.75), (live, 0.5)]),
            Err(GraphError::DuplicateSynapseWeightUpdate(live))
        );
        assert_eq!(graph.synapse(live).unwrap().weight_na, 1.0);
        assert_eq!(graph.mutation_revision(), revision_before_failure);

        graph
            .update_synapse_weights_atomic(&[(live, 0.75)])
            .unwrap();
        let updated = graph.synapse(live).unwrap();
        assert_eq!(updated.weight_na, 0.75);
        assert_eq!(updated.polarity, SynapsePolarity::Excitatory);
        assert_eq!(updated.delay_steps, 2);
        assert_eq!(graph.mutation_revision(), revision_before_failure + 1);
        graph
            .update_synapse_weights_atomic(&[(live, 0.75)])
            .unwrap();
        assert_eq!(graph.mutation_revision(), revision_before_failure + 1);
    }
}
