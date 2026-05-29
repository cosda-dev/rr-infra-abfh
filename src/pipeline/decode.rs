use crate::core::AbfhInstruction;
use crate::isa::abi_layer::normalize_abi_opcode;

#[inline]
pub fn decode(instr: &AbfhInstruction) -> Option<()> {
    normalize_abi_opcode(instr.abi_opcode).ok()?;
    Some(())
}
