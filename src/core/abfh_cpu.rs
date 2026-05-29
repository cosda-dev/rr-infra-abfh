use crate::core::{AbfhDecodeError, AbfhDecoder, AbfhExecuteError, AbfhExecutor, AbfhInstruction};

#[derive(Debug)]
pub struct AbfhCpu {
    decoder: AbfhDecoder,
    executor: AbfhExecutor,
}

impl AbfhCpu {
    pub const fn new(decoder: AbfhDecoder, executor: AbfhExecutor) -> Self {
        Self { decoder, executor }
    }

    pub fn execute(&self, instr: &AbfhInstruction) -> Result<alloc::vec::Vec<u8>, AbfhExecuteError> {
        let decoded = self
            .decoder
            .decode(instr.fbi_id)
            .map_err(|_| AbfhExecuteError::Decode(AbfhDecodeError::InvalidFbi))?;
        self.executor.execute(instr, decoded)
    }
}
