//! Generation-safe slot allocation for graph entity handles.

use super::snapshot::{GraphSnapshotError, SlotAllocatorSnapshot, SlotSnapshot};

#[derive(Debug, Clone, Copy)]
struct SlotState {
    generation: u32,
    occupied: bool,
    retired: bool,
}

#[derive(Debug, Clone, Default)]
pub(crate) struct SlotAllocator {
    slots: Vec<SlotState>,
    free: Vec<u32>,
}

impl SlotAllocator {
    pub(crate) fn allocate(&mut self) -> Option<(u32, u32)> {
        while let Some(slot) = self.free.pop() {
            let state = self.slots.get_mut(slot as usize)?;
            if state.retired || state.occupied {
                continue;
            }
            state.occupied = true;
            return Some((slot, state.generation));
        }

        let slot = u32::try_from(self.slots.len()).ok()?;
        self.slots.push(SlotState {
            generation: 1,
            occupied: true,
            retired: false,
        });
        Some((slot, 1))
    }

    pub(crate) fn release(&mut self, slot: u32, generation: u32) -> bool {
        let Some(state) = self.slots.get_mut(slot as usize) else {
            return false;
        };
        if !state.occupied || state.generation != generation {
            return false;
        }

        state.occupied = false;
        if state.generation == u32::MAX {
            state.retired = true;
        } else {
            state.generation += 1;
            self.free.push(slot);
        }
        true
    }

    pub(crate) fn is_live(&self, slot: u32, generation: u32) -> bool {
        self.slots
            .get(slot as usize)
            .is_some_and(|state| state.occupied && !state.retired && state.generation == generation)
    }

    pub(crate) fn slot_count(&self) -> usize {
        self.slots.len()
    }

    pub(crate) fn occupied_count(&self) -> usize {
        self.slots.iter().filter(|state| state.occupied).count()
    }

    pub(crate) fn snapshot(&self) -> SlotAllocatorSnapshot {
        SlotAllocatorSnapshot {
            slots: self
                .slots
                .iter()
                .map(|state| SlotSnapshot {
                    generation: state.generation,
                    occupied: state.occupied,
                    retired: state.retired,
                })
                .collect(),
            free: self.free.clone(),
        }
    }

    pub(crate) fn from_snapshot(
        snapshot: SlotAllocatorSnapshot,
    ) -> Result<Self, GraphSnapshotError> {
        if snapshot.slots.len() > u32::MAX as usize {
            return Err(GraphSnapshotError::ResourceLimitExceeded(
                "allocator slot count",
            ));
        }
        let mut seen = std::collections::BTreeSet::new();
        for slot in &snapshot.free {
            if !seen.insert(*slot) {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "free list contains a duplicate slot",
                ));
            }
            let Some(state) = snapshot.slots.get(*slot as usize) else {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "free list references an out-of-range slot",
                ));
            };
            if state.occupied || state.retired {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "free list references an occupied or retired slot",
                ));
            }
        }

        for (index, state) in snapshot.slots.iter().enumerate() {
            if state.generation == 0 {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "slot generation must be non-zero",
                ));
            }
            if state.occupied && state.retired {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "slot cannot be both occupied and retired",
                ));
            }
            if state.retired && state.generation != u32::MAX {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "retired slot must have maximum generation",
                ));
            }
            let slot_index = u32::try_from(index)
                .map_err(|_| GraphSnapshotError::ResourceLimitExceeded("allocator slot count"))?;
            if !state.occupied && !state.retired && !seen.contains(&slot_index) {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "reusable slot is missing from free list",
                ));
            }
            if state.occupied && seen.contains(&slot_index) {
                return Err(GraphSnapshotError::InvalidAllocatorState(
                    "occupied slot appears in free list",
                ));
            }
        }

        Ok(Self {
            slots: snapshot
                .slots
                .into_iter()
                .map(|state| SlotState {
                    generation: state.generation,
                    occupied: state.occupied,
                    retired: state.retired,
                })
                .collect(),
            free: snapshot.free,
        })
    }

    #[cfg(test)]
    fn set_generation_for_test(&mut self, slot: u32, generation: u32) {
        let state = &mut self.slots[slot as usize];
        state.generation = generation;
    }

    #[cfg(test)]
    fn is_retired_for_test(&self, slot: u32) -> bool {
        self.slots[slot as usize].retired
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reuses_slot_with_incremented_generation() {
        let mut allocator = SlotAllocator::default();
        let first = allocator.allocate().expect("first slot");
        assert_eq!(first, (0, 1));
        assert!(allocator.release(first.0, first.1));
        let second = allocator.allocate().expect("reused slot");
        assert_eq!(second, (0, 2));
    }

    #[test]
    fn retires_slot_instead_of_wrapping_generation() {
        let mut allocator = SlotAllocator::default();
        let first = allocator.allocate().expect("first slot");
        allocator.set_generation_for_test(first.0, u32::MAX);
        assert!(allocator.release(first.0, u32::MAX));
        assert!(allocator.is_retired_for_test(first.0));

        let next = allocator.allocate().expect("new slot after retirement");
        assert_eq!(next, (1, 1));
    }

    #[test]
    fn stale_release_does_not_free_a_live_generation() {
        let mut allocator = SlotAllocator::default();
        let first = allocator.allocate().expect("first slot");
        assert!(!allocator.release(first.0, first.1 + 1));
        assert_eq!(allocator.allocate(), Some((1, 1)));
    }

    #[test]
    fn snapshot_round_trip_preserves_free_list_order_and_retired_slots() {
        let mut allocator = SlotAllocator::default();
        let first = allocator.allocate().unwrap();
        let second = allocator.allocate().unwrap();
        let third = allocator.allocate().unwrap();
        assert_eq!((first, second, third), ((0, 1), (1, 1), (2, 1)));

        assert!(allocator.release(first.0, first.1));
        assert!(allocator.release(third.0, third.1));
        allocator.set_generation_for_test(second.0, u32::MAX);
        assert!(allocator.release(second.0, u32::MAX));

        let snapshot = allocator.snapshot();
        let mut restored = SlotAllocator::from_snapshot(snapshot).unwrap();
        assert_eq!(restored.allocate(), Some((2, 2)));
        assert_eq!(restored.allocate(), Some((0, 2)));
        assert_eq!(restored.allocate(), Some((3, 1)));
    }

    #[test]
    fn snapshot_rejects_duplicate_or_invalid_free_slots() {
        let mut allocator = SlotAllocator::default();
        let live = allocator.allocate().unwrap();
        assert_eq!(live, (0, 1));
        let mut snapshot = allocator.snapshot();
        snapshot.free = vec![0, 0];
        assert!(matches!(
            SlotAllocator::from_snapshot(snapshot),
            Err(GraphSnapshotError::InvalidAllocatorState(_))
        ));
    }
}
