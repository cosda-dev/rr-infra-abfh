extern crate alloc;

use alloc::vec::Vec;
use rr_infra_hbi::{BridgeExec, HbiError, NormContext, RuntimeKind};

use crate::runtime::RuntimeBackend;

#[derive(Clone, Copy, Debug)]
pub struct NativeBackend;

impl BridgeExec for NativeBackend {
    fn runtime(&self) -> RuntimeKind {
        RuntimeKind::Rust
    }

    fn execute(&self, ctx: &NormContext) -> Result<Vec<u8>, HbiError> {
        let mut out = Vec::with_capacity(ctx.payload.len() + 2);
        out.extend_from_slice(b"N:");
        out.extend_from_slice(ctx.payload.as_slice());
        Ok(out)
    }
}

impl RuntimeBackend for NativeBackend {
    fn run(&self, payload: &[u8]) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(payload.len() + 2);
        out.extend_from_slice(b"N:");
        out.extend_from_slice(payload);
        Some(out)
    }
}
