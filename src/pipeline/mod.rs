mod commit;
mod decode;
mod execute;
mod fetch;

use alloc::vec::Vec;

use crate::core::{AbfhCpu, AbfhInstruction};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbfhCycleResult {
    pub output: Vec<u8>,
}

pub fn run_cycle(cpu: &AbfhCpu, instr: &AbfhInstruction) -> Option<AbfhCycleResult> {
    let fetched = fetch::fetch(instr)?;
    decode::decode(&fetched)?;
    let out = execute::execute(cpu, &fetched)?;
    commit::commit(out)
}
