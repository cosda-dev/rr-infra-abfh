use crate::core::AbfhInstruction;

#[inline]
pub fn fetch(instr: &AbfhInstruction) -> Option<AbfhInstruction> {
    if instr.payload.is_empty() {
        return None;
    }
    Some(instr.clone())
}
