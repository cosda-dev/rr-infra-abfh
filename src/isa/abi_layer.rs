use crate::core::AbiOpCode;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbiLayerError {
    Empty,
}

#[inline]
pub fn normalize_abi_opcode(op: AbiOpCode) -> Result<AbiOpCode, AbiLayerError> {
    if op.0 == 0 {
        return Err(AbiLayerError::Empty);
    }
    Ok(op)
}
