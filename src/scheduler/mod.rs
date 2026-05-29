extern crate alloc;

use alloc::collections::VecDeque;

use crate::core::AbfhInstruction;

#[derive(Default)]
pub struct AbfhScheduler {
    queue: VecDeque<AbfhInstruction>,
}

impl AbfhScheduler {
    pub const fn new() -> Self {
        Self {
            queue: VecDeque::new(),
        }
    }

    pub fn push(&mut self, instr: AbfhInstruction) {
        self.queue.push_back(instr);
    }

    pub fn pop(&mut self) -> Option<AbfhInstruction> {
        self.queue.pop_front()
    }

    pub fn len(&self) -> usize {
        self.queue.len()
    }
}
