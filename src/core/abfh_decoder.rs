use hace_fem_fan_fbi::Fbi64;
use rr_infra_hbi::{ExecutionTarget, RuntimeKind};

use crate::isa::fbi_layer::{decode_fbi64, DecodedFbiAddress};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbfhDecodeError {
    InvalidFbi,
    UnknownType,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AbfhDecoder;

impl AbfhDecoder {
    pub const fn new() -> Self {
        Self
    }

    pub fn decode(&self, fbi_id: u64) -> Result<DecodedFbiAddress, AbfhDecodeError> {
        let decoded = decode_fbi64(Fbi64(fbi_id)).ok_or(AbfhDecodeError::InvalidFbi)?;
        Ok(decoded)
    }

    pub fn runtime_hint(&self, decoded: DecodedFbiAddress) -> Result<RuntimeKind, AbfhDecodeError> {
        match decoded.type_id {
            // CEP => wasm
            0x5 => Ok(RuntimeKind::Wasm),
            // NEP/ME/APE/FEM => native runtime by default in P0
            0x1 | 0x2 | 0x3 | 0x4 => Ok(RuntimeKind::Rust),
            _ => Err(AbfhDecodeError::UnknownType),
        }
    }

    pub fn target_hint(&self, runtime: RuntimeKind) -> ExecutionTarget {
        match runtime {
            RuntimeKind::Wasm => ExecutionTarget::LocalWasm,
            RuntimeKind::Rust | RuntimeKind::So | RuntimeKind::Dll => ExecutionTarget::LocalNative,
            RuntimeKind::Php | RuntimeKind::Python => ExecutionTarget::Pass,
        }
    }
}
