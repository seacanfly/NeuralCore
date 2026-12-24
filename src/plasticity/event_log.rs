//! Bounded, deterministic FIFO log of committed plasticity weight changes.

use std::collections::VecDeque;

use serde::{Deserialize, Serialize};

use crate::domain::{SimStep, SynapseId};

use super::homeostasis::{DEFAULT_LEARNING_EVENT_LOG_CAPACITY, MAX_LEARNING_EVENT_LOG_CAPACITY};

/// Stable ordering key for plasticity rules in one simulation step.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum LearningRule {
    Stdp,
    Hebbian,
    Homeostasis,
}

/// Typed cause of one committed weight change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LearningEventReason {
    StdpPotentiation,
    StdpDepression,
    HebbianCoActivityPotentiation,
    HebbianPostOnlyDepression,
    HomeostasisBelowTargetPotentiation,
    HomeostasisAboveTargetDepression,
}

impl LearningEventReason {
    fn matches_rule(self, rule: LearningRule) -> bool {
        matches!(
            (rule, self),
            (
                LearningRule::Stdp,
                Self::StdpPotentiation | Self::StdpDepression
            ) | (
                LearningRule::Hebbian,
                Self::HebbianCoActivityPotentiation | Self::HebbianPostOnlyDepression
            ) | (
                LearningRule::Homeostasis,
                Self::HomeostasisBelowTargetPotentiation | Self::HomeostasisAboveTargetDepression
            )
        )
    }
}

/// An unsequenced candidate change; only committed changes are appended.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LearningEventDraft {
    pub rule: LearningRule,
    pub synapse_id: SynapseId,
    pub old_weight_na: f64,
    pub new_weight_na: f64,
    pub reason: LearningEventReason,
}

/// Immutable, globally sequenced record of one actual weight change.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct LearningEvent {
    pub sequence: u64,
    pub step: SimStep,
    pub rule: LearningRule,
    pub synapse_id: SynapseId,
    pub old_weight_na: f64,
    pub new_weight_na: f64,
    pub reason: LearningEventReason,
}

/// Portable state of a bounded learning-event log.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LearningEventLogSnapshot {
    pub capacity: usize,
    pub next_sequence: u64,
    pub dropped_count: u64,
    pub events: Vec<LearningEvent>,
}

/// Errors are checked before the log is mutated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LearningEventLogError {
    InvalidCapacity,
    InvalidSnapshot,
    InvalidEvent,
    SequenceOverflow,
    DroppedCountOverflow,
}

impl std::fmt::Display for LearningEventLogError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidCapacity => write!(formatter, "invalid learning-event log capacity"),
            Self::InvalidSnapshot => write!(formatter, "invalid learning-event log snapshot"),
            Self::InvalidEvent => write!(formatter, "invalid learning-event draft"),
            Self::SequenceOverflow => write!(formatter, "learning-event sequence overflow"),
            Self::DroppedCountOverflow => write!(formatter, "learning-event drop counter overflow"),
        }
    }
}

impl std::error::Error for LearningEventLogError {}

/// A fixed-capacity FIFO retaining the newest committed weight-change events.
#[derive(Debug, Clone, PartialEq)]
pub struct LearningEventLog {
    capacity: usize,
    next_sequence: u64,
    dropped_count: u64,
    events: VecDeque<LearningEvent>,
}

impl Default for LearningEventLog {
    fn default() -> Self {
        Self::new(DEFAULT_LEARNING_EVENT_LOG_CAPACITY)
            .expect("the default learning-event log capacity is valid")
    }
}

impl LearningEventLog {
    pub fn new(capacity: usize) -> Result<Self, LearningEventLogError> {
        if !(1..=MAX_LEARNING_EVENT_LOG_CAPACITY).contains(&capacity) {
            return Err(LearningEventLogError::InvalidCapacity);
        }
        Ok(Self {
            capacity,
            next_sequence: 1,
            dropped_count: 0,
            events: VecDeque::with_capacity(capacity.min(4_096)),
        })
    }

    /// Append a batch atomically. The batch is ordered by (rule, SynapseId),
    /// independent of the order in which rule implementations produced it.
    pub fn append_batch(
        &mut self,
        step: SimStep,
        drafts: &[LearningEventDraft],
    ) -> Result<Vec<LearningEvent>, LearningEventLogError> {
        let mut ordered = drafts.to_vec();
        ordered.sort_by_key(|event| (event.rule, event.synapse_id));
        for event in &ordered {
            if !event.old_weight_na.is_finite()
                || !event.new_weight_na.is_finite()
                || event.old_weight_na == event.new_weight_na
                || !event.reason.matches_rule(event.rule)
            {
                return Err(LearningEventLogError::InvalidEvent);
            }
        }

        let count =
            u64::try_from(ordered.len()).map_err(|_| LearningEventLogError::SequenceOverflow)?;
        let next_sequence = self
            .next_sequence
            .checked_add(count)
            .ok_or(LearningEventLogError::SequenceOverflow)?;
        let evictions = self
            .events
            .len()
            .saturating_add(ordered.len())
            .saturating_sub(self.capacity);
        let dropped_count = self
            .dropped_count
            .checked_add(
                u64::try_from(evictions)
                    .map_err(|_| LearningEventLogError::DroppedCountOverflow)?,
            )
            .ok_or(LearningEventLogError::DroppedCountOverflow)?;

        let mut appended = Vec::with_capacity(ordered.len());
        for (offset, draft) in ordered.into_iter().enumerate() {
            let sequence = self.next_sequence
                + u64::try_from(offset).map_err(|_| LearningEventLogError::SequenceOverflow)?;
            appended.push(LearningEvent {
                sequence,
                step,
                rule: draft.rule,
                synapse_id: draft.synapse_id,
                old_weight_na: draft.old_weight_na,
                new_weight_na: draft.new_weight_na,
                reason: draft.reason,
            });
        }

        for event in &appended {
            if self.events.len() == self.capacity {
                self.events.pop_front();
            }
            self.events.push_back(*event);
        }
        self.next_sequence = next_sequence;
        self.dropped_count = dropped_count;
        Ok(appended)
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn next_sequence(&self) -> u64 {
        self.next_sequence
    }

    pub fn dropped_count(&self) -> u64 {
        self.dropped_count
    }

    pub fn events(&self) -> impl ExactSizeIterator<Item = &LearningEvent> {
        self.events.iter()
    }

    pub fn snapshot(&self) -> LearningEventLogSnapshot {
        LearningEventLogSnapshot {
            capacity: self.capacity,
            next_sequence: self.next_sequence,
            dropped_count: self.dropped_count,
            events: self.events.iter().copied().collect(),
        }
    }

    pub fn from_snapshot(
        snapshot: LearningEventLogSnapshot,
    ) -> Result<Self, LearningEventLogError> {
        if !(1..=MAX_LEARNING_EVENT_LOG_CAPACITY).contains(&snapshot.capacity)
            || snapshot.events.len() > snapshot.capacity
            || snapshot.next_sequence == 0
        {
            return Err(LearningEventLogError::InvalidSnapshot);
        }
        let retained_count = u64::try_from(snapshot.events.len())
            .map_err(|_| LearningEventLogError::InvalidSnapshot)?;
        let recorded_count = snapshot
            .dropped_count
            .checked_add(retained_count)
            .ok_or(LearningEventLogError::InvalidSnapshot)?;
        if recorded_count != snapshot.next_sequence - 1 {
            return Err(LearningEventLogError::InvalidSnapshot);
        }

        let mut expected_sequence = snapshot
            .dropped_count
            .checked_add(1)
            .ok_or(LearningEventLogError::InvalidSnapshot)?;
        for event in &snapshot.events {
            if event.sequence != expected_sequence
                || !event.old_weight_na.is_finite()
                || !event.new_weight_na.is_finite()
                || event.old_weight_na == event.new_weight_na
                || !event.reason.matches_rule(event.rule)
            {
                return Err(LearningEventLogError::InvalidSnapshot);
            }
            expected_sequence = expected_sequence
                .checked_add(1)
                .ok_or(LearningEventLogError::InvalidSnapshot)?;
        }
        Ok(Self {
            capacity: snapshot.capacity,
            next_sequence: snapshot.next_sequence,
            dropped_count: snapshot.dropped_count,
            events: snapshot.events.into(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::SynapseId;

    fn draft(rule: LearningRule, slot: u32) -> LearningEventDraft {
        let reason = match rule {
            LearningRule::Stdp => LearningEventReason::StdpPotentiation,
            LearningRule::Hebbian => LearningEventReason::HebbianCoActivityPotentiation,
            LearningRule::Homeostasis => LearningEventReason::HomeostasisBelowTargetPotentiation,
        };
        LearningEventDraft {
            rule,
            synapse_id: SynapseId::new(slot, 1),
            old_weight_na: 0.5,
            new_weight_na: 0.75,
            reason,
        }
    }

    #[test]
    fn event_log_sorts_batches_and_assigns_monotonic_sequences() {
        let mut log = LearningEventLog::new(8).unwrap();
        let appended = log
            .append_batch(
                SimStep::new(7),
                &[
                    draft(LearningRule::Homeostasis, 2),
                    draft(LearningRule::Stdp, 3),
                    draft(LearningRule::Hebbian, 4),
                    draft(LearningRule::Stdp, 1),
                ],
            )
            .unwrap();
        assert_eq!(
            appended
                .iter()
                .map(|event| (event.rule, event.synapse_id.slot()))
                .collect::<Vec<_>>(),
            vec![
                (LearningRule::Stdp, 1),
                (LearningRule::Stdp, 3),
                (LearningRule::Hebbian, 4),
                (LearningRule::Homeostasis, 2),
            ]
        );
        assert_eq!(
            appended
                .iter()
                .map(|event| event.sequence)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 4]
        );
        assert!(appended.iter().all(|event| event.step == SimStep::new(7)));
        assert_eq!(log.next_sequence(), 5);
        assert_eq!(log.dropped_count(), 0);

        let mut replay = LearningEventLog::new(8).unwrap();
        replay
            .append_batch(
                SimStep::new(7),
                &[
                    draft(LearningRule::Homeostasis, 2),
                    draft(LearningRule::Stdp, 3),
                    draft(LearningRule::Hebbian, 4),
                    draft(LearningRule::Stdp, 1),
                ],
            )
            .unwrap();
        assert_eq!(replay.snapshot(), log.snapshot());
    }

    #[test]
    fn hc_017_evicts_oldest_events_and_tracks_drop_count() {
        let mut log = LearningEventLog::new(3).unwrap();
        log.append_batch(
            SimStep::ZERO,
            &[
                draft(LearningRule::Stdp, 1),
                draft(LearningRule::Hebbian, 2),
            ],
        )
        .unwrap();
        log.append_batch(
            SimStep::new(1),
            &[
                draft(LearningRule::Homeostasis, 3),
                draft(LearningRule::Stdp, 4),
                draft(LearningRule::Hebbian, 5),
            ],
        )
        .unwrap();
        let events = log.events().copied().collect::<Vec<_>>();
        assert_eq!(
            events
                .iter()
                .map(|event| event.sequence)
                .collect::<Vec<_>>(),
            vec![3, 4, 5]
        );
        assert_eq!(log.dropped_count(), 2);
        assert_eq!(log.next_sequence(), 6);
    }

    #[test]
    fn event_log_capacity_one_and_snapshot_round_trip() {
        let mut log = LearningEventLog::new(1).unwrap();
        log.append_batch(SimStep::ZERO, &[draft(LearningRule::Stdp, 1)])
            .unwrap();
        log.append_batch(SimStep::new(1), &[draft(LearningRule::Hebbian, 2)])
            .unwrap();
        let restored = LearningEventLog::from_snapshot(log.snapshot()).unwrap();
        assert_eq!(restored, log);
        assert_eq!(restored.events().next().unwrap().sequence, 2);
        assert_eq!(restored.dropped_count(), 1);
    }

    #[test]
    fn event_log_rejects_invalid_capacity_event_and_snapshot_atomically() {
        assert!(matches!(
            LearningEventLog::new(0),
            Err(LearningEventLogError::InvalidCapacity)
        ));
        assert_eq!(
            LearningEventLog::new(MAX_LEARNING_EVENT_LOG_CAPACITY)
                .unwrap()
                .capacity(),
            MAX_LEARNING_EVENT_LOG_CAPACITY
        );
        assert!(matches!(
            LearningEventLog::new(MAX_LEARNING_EVENT_LOG_CAPACITY + 1),
            Err(LearningEventLogError::InvalidCapacity)
        ));
        let mut log = LearningEventLog::new(1).unwrap();
        let mut invalid = draft(LearningRule::Stdp, 1);
        invalid.new_weight_na = f64::NAN;
        assert_eq!(
            log.append_batch(SimStep::ZERO, &[invalid]),
            Err(LearningEventLogError::InvalidEvent)
        );
        assert_eq!(log.next_sequence(), 1);
        assert_eq!(log.dropped_count(), 0);
        assert!(log.events().next().is_none());

        let mut snapshot = log.snapshot();
        snapshot.next_sequence = 0;
        assert_eq!(
            LearningEventLog::from_snapshot(snapshot),
            Err(LearningEventLogError::InvalidSnapshot)
        );
    }

    #[test]
    fn hc_020_retains_newest_capacity_events_when_append_batch_overflows() {
        let mut log = LearningEventLog::new(3).unwrap();
        let appended = log
            .append_batch(
                SimStep::new(4),
                &[
                    draft(LearningRule::Stdp, 1),
                    draft(LearningRule::Hebbian, 2),
                    draft(LearningRule::Homeostasis, 3),
                    draft(LearningRule::Stdp, 4),
                    draft(LearningRule::Hebbian, 5),
                ],
            )
            .unwrap();

        assert_eq!(
            appended
                .iter()
                .map(|event| event.sequence)
                .collect::<Vec<_>>(),
            vec![1, 2, 3, 4, 5]
        );
        assert_eq!(
            log.events().map(|event| event.sequence).collect::<Vec<_>>(),
            vec![3, 4, 5]
        );
        assert_eq!(log.dropped_count(), 2);
        assert_eq!(log.next_sequence(), 6);
    }

    #[test]
    fn hc_018_preflights_sequence_and_drop_counter_overflow() {
        let mut sequence_log = LearningEventLog::new(1).unwrap();
        sequence_log
            .append_batch(SimStep::ZERO, &[draft(LearningRule::Stdp, 1)])
            .unwrap();
        sequence_log.next_sequence = u64::MAX;
        sequence_log.dropped_count = u64::MAX - 2;
        assert_eq!(
            sequence_log.append_batch(SimStep::ZERO, &[draft(LearningRule::Stdp, 1)]),
            Err(LearningEventLogError::SequenceOverflow)
        );
        assert_eq!(sequence_log.next_sequence(), u64::MAX);
        assert_eq!(sequence_log.dropped_count(), u64::MAX - 2);

        let mut drop_log = LearningEventLog::new(1).unwrap();
        drop_log
            .append_batch(SimStep::ZERO, &[draft(LearningRule::Stdp, 1)])
            .unwrap();
        drop_log.dropped_count = u64::MAX;
        assert_eq!(
            drop_log.append_batch(SimStep::new(1), &[draft(LearningRule::Hebbian, 2)]),
            Err(LearningEventLogError::DroppedCountOverflow)
        );
        assert_eq!(drop_log.next_sequence(), 2);
        assert_eq!(drop_log.dropped_count(), u64::MAX);
        assert_eq!(drop_log.events().next().unwrap().sequence, 1);
    }
}
