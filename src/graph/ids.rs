//! Generation-safe slot allocation for graph entity handles.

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
}
