use alloc::vec::Vec;

use crate::core::{AbfhCpu, AbfhInstruction};

#[inline]
pub fn execute(cpu: &AbfhCpu, instr: &AbfhInstruction) -> Option<Vec<u8>> {
    cpu.execute(instr).ok()
}
