extern crate alloc;

use alloc::vec::Vec;
use rr_infra_hbi::{BridgeExec, HbiError, NormContext, RuntimeKind};

use crate::runtime::RuntimeBackend;

#[derive(Clone, Copy, Debug)]
pub struct WasmBackend;

impl BridgeExec for WasmBackend {
    fn runtime(&self) -> RuntimeKind {
        RuntimeKind::Wasm
    }

    fn execute(&self, ctx: &NormContext) -> Result<Vec<u8>, HbiError> {
        let mut out = Vec::with_capacity(ctx.payload.len() + 2);
        out.extend_from_slice(b"W:");
        out.extend_from_slice(ctx.payload.as_slice());
        Ok(out)
    }
}

impl RuntimeBackend for WasmBackend {
    fn run(&self, payload: &[u8]) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(payload.len() + 2);
        out.extend_from_slice(b"W:");
        out.extend_from_slice(payload);
        Some(out)
    }
}
