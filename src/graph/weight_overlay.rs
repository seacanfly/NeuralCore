//! Sparse per-step overlay for transactional plasticity composition.
//!
//! Only synapses whose weights are touched are retained here. The immutable
//! graph remains the source of topology and identity until one final atomic
//! batch is committed.

use std::collections::BTreeMap;

use crate::domain::{GraphError, NeuronId, Synapse, SynapseId};

use super::SparseGraph;

#[derive(Debug, Clone, Copy)]
struct WeightChange {
    original: f64,
    current: f64,
}

/// Per-transaction weight overlay; memory is O(number of touched synapses).
#[derive(Debug, Default)]
pub(crate) struct SynapseWeightOverlay {
    changes: BTreeMap<SynapseId, WeightChange>,
}

impl SynapseWeightOverlay {
    pub(crate) fn all_synapses(&self, graph: &SparseGraph) -> Vec<Synapse> {
        graph
            .all_synapses()
            .into_iter()
            .map(|synapse| self.apply(synapse))
            .collect()
    }

    pub(crate) fn incoming_synapses(
        &self,
        graph: &SparseGraph,
        neuron_id: NeuronId,
    ) -> Result<Vec<Synapse>, GraphError> {
        Ok(graph
            .incoming_synapses(neuron_id)?
            .into_iter()
            .map(|synapse| self.apply(synapse))
            .collect())
    }

    pub(crate) fn set_weight(
        &mut self,
        graph: &SparseGraph,
        synapse_id: SynapseId,
        weight_na: f64,
    ) -> Result<(), GraphError> {
        let original = graph.synapse(synapse_id)?.weight_na;
        let change = self.changes.entry(synapse_id).or_insert(WeightChange {
            original,
            current: original,
        });
        change.current = weight_na;
        Ok(())
    }

    pub(crate) fn updates(&self) -> Vec<(SynapseId, f64)> {
        self.changes
            .iter()
            .filter_map(|(id, change)| {
                (change.original != change.current).then_some((*id, change.current))
            })
            .collect()
    }

    fn apply(&self, mut synapse: Synapse) -> Synapse {
        if let Some(change) = self.changes.get(&synapse.id) {
            synapse.weight_na = change.current;
        }
        synapse
    }
}
