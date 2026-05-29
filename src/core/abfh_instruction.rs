extern crate alloc;

use alloc::vec::Vec;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbiOpCode(pub u16);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HbiExecutionPolicy {
    pub dynamic_allowed: bool,
    pub authority_level: u8,
}

impl Default for HbiExecutionPolicy {
    fn default() -> Self {
        Self {
            dynamic_allowed: true,
            authority_level: 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AbfhInstruction {
    pub abi_opcode: AbiOpCode,
    pub fbi_id: u64,
    pub hbi_policy: HbiExecutionPolicy,
    pub payload: Vec<u8>,
}

impl AbfhInstruction {
    pub fn new(abi_opcode: AbiOpCode, fbi_id: u64, payload: Vec<u8>) -> Self {
        Self {
            abi_opcode,
            fbi_id,
            hbi_policy: HbiExecutionPolicy::default(),
            payload,
        }
    }
}
