//! Transactional composition of the supported plasticity rules.
//!
//! Each step is evaluated against an isolated graph clone. Rules run in the
//! documented order, so later rules observe earlier proposals. The original
//! graph, engine states and event log are committed only after every rule and
//! the complete event batch validate successfully.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::{Display, Formatter};

use serde::{Deserialize, Serialize};

use crate::domain::{GraphError, NeuronId, SimStep, SynapseId};
use crate::graph::SparseGraph;

use super::{
    HebbianEngine, HebbianEngineSnapshot, HebbianError, HebbianStepReport, HebbianUpdateReason,
    HomeostasisEngine, HomeostasisEngineSnapshot, HomeostasisError, HomeostasisStepReport,
    HomeostasisUpdateReason, LearningEvent, LearningEventDraft, LearningEventLog,
    LearningEventLogError, LearningEventReason, LearningRule, StdpEngine, StdpEngineSnapshot,
    StdpError, StdpStepReport,
};

/// Immutable selection of plasticity rules for a coordinator instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlasticityMode {
    StdpOnly,
    HebbianOnly,
    HomeostasisOnly,
    Combined,
}

/// One successful coordinator step and the rule-specific reports.
#[derive(Debug, Clone, PartialEq)]
pub struct PlasticityStepReport {
    pub step: SimStep,
    pub mode: PlasticityMode,
    pub stdp: Option<StdpStepReport>,
    pub hebbian: Option<HebbianStepReport>,
    pub homeostasis: Option<HomeostasisStepReport>,
    pub appended_events: Vec<LearningEvent>,
    pub committed_weight_updates: usize,
}

/// Coordinator construction, rule processing or transactional commit failure.
#[derive(Debug, Clone, PartialEq)]
pub enum PlasticityCoordinatorError {
    InvalidModeConfiguration,
    IncompatibleCombinedBounds,
    ExistingWeightOutsideCombinedBounds(SynapseId),
    Stdp(StdpError),
    Hebbian(HebbianError),
    Homeostasis(HomeostasisError),
    EventLog(LearningEventLogError),
    Graph(GraphError),
}

impl Display for PlasticityCoordinatorError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidModeConfiguration => {
                write!(formatter, "plasticity engines do not match selected mode")
            }
            Self::IncompatibleCombinedBounds => {
                write!(
                    formatter,
                    "combined plasticity rules must share the [0, w_max] interval"
                )
            }
            Self::ExistingWeightOutsideCombinedBounds(id) => {
                write!(
                    formatter,
                    "synapse {id:?} is outside the combined [0, w_max] interval"
                )
            }
            Self::Stdp(error) => Display::fmt(error, formatter),
            Self::Hebbian(error) => Display::fmt(error, formatter),
            Self::Homeostasis(error) => Display::fmt(error, formatter),
            Self::EventLog(error) => Display::fmt(error, formatter),
            Self::Graph(error) => Display::fmt(error, formatter),
        }
    }
}

impl Error for PlasticityCoordinatorError {}

impl From<StdpError> for PlasticityCoordinatorError {
    fn from(value: StdpError) -> Self {
        Self::Stdp(value)
    }
}

impl From<HebbianError> for PlasticityCoordinatorError {
    fn from(value: HebbianError) -> Self {
        Self::Hebbian(value)
    }
}

impl From<HomeostasisError> for PlasticityCoordinatorError {
    fn from(value: HomeostasisError) -> Self {
        Self::Homeostasis(value)
    }
}

impl From<LearningEventLogError> for PlasticityCoordinatorError {
    fn from(value: LearningEventLogError) -> Self {
        Self::EventLog(value)
    }
}

impl From<GraphError> for PlasticityCoordinatorError {
    fn from(value: GraphError) -> Self {
        Self::Graph(value)
    }
}

/// Portable, versioned state of all selected rules and their bounded event log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlasticityCoordinatorSnapshot {
    pub schema_version: u32,
    pub mode: PlasticityMode,
    pub stdp: Option<StdpEngineSnapshot>,
    pub hebbian: Option<HebbianEngineSnapshot>,
    pub homeostasis: Option<HomeostasisEngineSnapshot>,
    pub event_log: super::LearningEventLogSnapshot,
}

pub const PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION: u32 = 1;

/// Runs the selected rules in a deterministic, all-or-nothing transaction.
#[derive(Debug)]
pub struct PlasticityCoordinator {
    mode: PlasticityMode,
    stdp: Option<StdpEngine>,
    hebbian: Option<HebbianEngine>,
    homeostasis: Option<HomeostasisEngine>,
    event_log: LearningEventLog,
}

impl PlasticityCoordinator {
    pub fn new(
        mode: PlasticityMode,
        graph: &SparseGraph,
        stdp: Option<StdpEngine>,
        hebbian: Option<HebbianEngine>,
        homeostasis: Option<HomeostasisEngine>,
        event_log: LearningEventLog,
    ) -> Result<Self, PlasticityCoordinatorError> {
        let valid = match mode {
            PlasticityMode::StdpOnly => {
                stdp.is_some() && hebbian.is_none() && homeostasis.is_none()
            }
            PlasticityMode::HebbianOnly => {
                stdp.is_none() && hebbian.is_some() && homeostasis.is_none()
            }
            PlasticityMode::HomeostasisOnly => {
                stdp.is_none() && hebbian.is_none() && homeostasis.is_some()
            }
            PlasticityMode::Combined => {
                stdp.is_some() && hebbian.is_some() && homeostasis.is_some()
            }
        };
        if !valid {
            return Err(PlasticityCoordinatorError::InvalidModeConfiguration);
        }
        validate_combined_bounds(
            mode,
            graph,
            stdp.as_ref(),
            hebbian.as_ref(),
            homeostasis.as_ref(),
        )?;
        Ok(Self {
            mode,
            stdp,
            hebbian,
            homeostasis,
            event_log,
        })
    }

    pub fn mode(&self) -> PlasticityMode {
        self.mode
    }

    pub fn event_log(&self) -> &LearningEventLog {
        &self.event_log
    }

    pub fn snapshot(&self) -> PlasticityCoordinatorSnapshot {
        PlasticityCoordinatorSnapshot {
            schema_version: PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION,
            mode: self.mode,
            stdp: self.stdp.as_ref().map(StdpEngine::snapshot),
            hebbian: self.hebbian.as_ref().map(HebbianEngine::snapshot),
            homeostasis: self.homeostasis.as_ref().map(HomeostasisEngine::snapshot),
            event_log: self.event_log.snapshot(),
        }
    }

    pub fn restore(
        snapshot: PlasticityCoordinatorSnapshot,
        graph: &SparseGraph,
    ) -> Result<Self, PlasticityCoordinatorError> {
        if snapshot.schema_version != PLASTICITY_COORDINATOR_SNAPSHOT_SCHEMA_VERSION {
            return Err(PlasticityCoordinatorError::InvalidModeConfiguration);
        }
        let stdp = snapshot
            .stdp
            .map(|state| StdpEngine::restore(state, graph))
            .transpose()?;
        let hebbian = snapshot
            .hebbian
            .map(|state| HebbianEngine::restore(state, graph))
            .transpose()?;
        let homeostasis = snapshot
            .homeostasis
            .map(|state| HomeostasisEngine::restore(state, graph))
            .transpose()?;
        let event_log = LearningEventLog::from_snapshot(snapshot.event_log)?;
        Self::new(snapshot.mode, graph, stdp, hebbian, homeostasis, event_log)
    }

    pub fn process_step(
        &mut self,
        graph: &mut SparseGraph,
        step: SimStep,
        spikes: &[NeuronId],
    ) -> Result<PlasticityStepReport, PlasticityCoordinatorError> {
        validate_combined_bounds(
            self.mode,
            graph,
            self.stdp.as_ref(),
            self.hebbian.as_ref(),
            self.homeostasis.as_ref(),
        )?;

        // The staged graph shares the graph identity token, but all graph
        // weight mutations remain isolated until the final atomic batch.
        let original_weights: BTreeMap<SynapseId, f64> = graph
            .all_synapses()
            .into_iter()
            .map(|synapse| (synapse.id, synapse.weight_na))
            .collect();
        let mut staged_graph = graph.staged_clone();
        let mut staged_stdp = self.stdp.as_ref().map(StdpEngine::staged_clone);
        let mut staged_hebbian = self.hebbian.as_ref().map(HebbianEngine::staged_clone);
        let mut staged_homeostasis = self
            .homeostasis
            .as_ref()
            .map(HomeostasisEngine::staged_clone);

        let stdp_report = if let Some(engine) = staged_stdp.as_mut() {
            Some(engine.process_step(&mut staged_graph, step, spikes)?)
        } else {
            None
        };
        let hebbian_report = if let Some(engine) = staged_hebbian.as_mut() {
            Some(engine.process_step(&mut staged_graph, step, spikes)?)
        } else {
            None
        };
        let homeostasis_report = if let Some(engine) = staged_homeostasis.as_mut() {
            Some(engine.process_step(&mut staged_graph, step, spikes)?)
        } else {
            None
        };

        let mut final_weights = Vec::new();
        for synapse in staged_graph.all_synapses() {
            let old_weight = original_weights
                .get(&synapse.id)
                .copied()
                .ok_or(GraphError::StaleSynapseId(synapse.id))?;
            if old_weight != synapse.weight_na {
                final_weights.push((synapse.id, synapse.weight_na));
            }
        }

        let mut drafts = Vec::new();
        if let Some(report) = &stdp_report {
            for update in &report.weight_updates {
                if update.old_weight_na == update.new_weight_na {
                    continue;
                }
                drafts.push(LearningEventDraft {
                    rule: LearningRule::Stdp,
                    synapse_id: update.synapse_id,
                    old_weight_na: update.old_weight_na,
                    new_weight_na: update.new_weight_na,
                    reason: if update.new_weight_na > update.old_weight_na {
                        LearningEventReason::StdpPotentiation
                    } else {
                        LearningEventReason::StdpDepression
                    },
                });
            }
        }
        if let Some(report) = &hebbian_report {
            for update in &report.weight_updates {
                drafts.push(LearningEventDraft {
                    rule: LearningRule::Hebbian,
                    synapse_id: update.synapse_id,
                    old_weight_na: update.old_weight_na,
                    new_weight_na: update.new_weight_na,
                    reason: match update.reason {
                        HebbianUpdateReason::CoActivityPotentiation => {
                            LearningEventReason::HebbianCoActivityPotentiation
                        }
                        HebbianUpdateReason::PostOnlyDepression => {
                            LearningEventReason::HebbianPostOnlyDepression
                        }
                    },
                });
            }
        }
        if let Some(report) = &homeostasis_report {
            for update in &report.weight_updates {
                drafts.push(LearningEventDraft {
                    rule: LearningRule::Homeostasis,
                    synapse_id: update.synapse_id,
                    old_weight_na: update.old_weight_na,
                    new_weight_na: update.new_weight_na,
                    reason: match update.reason {
                        HomeostasisUpdateReason::BelowTargetPotentiation => {
                            LearningEventReason::HomeostasisBelowTargetPotentiation
                        }
                        HomeostasisUpdateReason::AboveTargetDepression => {
                            LearningEventReason::HomeostasisAboveTargetDepression
                        }
                    },
                });
            }
        }

        // Prepare the event log first. A capacity/sequence error must not
        // leave graph weights or engine state partially committed.
        let mut staged_log = self.event_log.clone();
        let appended_events = staged_log.append_batch(step, &drafts)?;

        graph.update_synapse_weights_atomic(&final_weights)?;

        self.stdp = staged_stdp;
        self.hebbian = staged_hebbian;
        self.homeostasis = staged_homeostasis;
        self.event_log = staged_log;

        Ok(PlasticityStepReport {
            step,
            mode: self.mode,
            stdp: stdp_report,
            hebbian: hebbian_report,
            homeostasis: homeostasis_report,
            appended_events,
            committed_weight_updates: final_weights.len(),
        })
    }
}

fn validate_combined_bounds(
    mode: PlasticityMode,
    graph: &SparseGraph,
    stdp: Option<&StdpEngine>,
    hebbian: Option<&HebbianEngine>,
    homeostasis: Option<&HomeostasisEngine>,
) -> Result<(), PlasticityCoordinatorError> {
    if mode != PlasticityMode::Combined {
        return Ok(());
    }
    let stdp_config = stdp.expect("mode validated").config();
    let hebbian_config = hebbian.expect("mode validated").config();
    let homeostasis_config = homeostasis.expect("mode validated").config();
    if stdp_config.w_min_na != 0.0
        || stdp_config.w_max_na != hebbian_config.w_max_na
        || homeostasis_config.weight_min_na != 0.0
        || homeostasis_config.weight_max_na != hebbian_config.w_max_na
    {
        return Err(PlasticityCoordinatorError::IncompatibleCombinedBounds);
    }
    for synapse in graph.all_synapses() {
        if !synapse.weight_na.is_finite()
            || synapse.weight_na < 0.0
            || synapse.weight_na > hebbian_config.w_max_na
        {
            return Err(
                PlasticityCoordinatorError::ExistingWeightOutsideCombinedBounds(synapse.id),
            );
        }
    }
    Ok(())
}
