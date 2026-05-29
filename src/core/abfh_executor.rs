extern crate alloc;

use alloc::vec::Vec;

use rr_infra_dna::HookAuthorityClass;
use rr_infra_hbi::{
    DefaultMeshResolver, DefaultPayloadNormalizer, ExecutionPolicy, FanCallKind, HbiError,
    HbiRequest, HbiRouter, MeshResolver, PayloadNormalizer, PolicyEnforcer,
};

use crate::core::{AbfhDecodeError, AbfhDecoder, AbfhInstruction};
use crate::isa::fbi_layer::DecodedFbiAddress;
use crate::runtime::{CloudBackend, NativeBackend, RuntimeBackend, WasmBackend};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbfhExecuteError {
    Decode(AbfhDecodeError),
    Hbi(HbiError),
    Backend,
}

impl From<HbiError> for AbfhExecuteError {
    fn from(value: HbiError) -> Self {
        Self::Hbi(value)
    }
}

#[derive(Debug)]
pub struct AbfhExecutor {
    decoder: AbfhDecoder,
    native: NativeBackend,
    wasm: WasmBackend,
    cloud: CloudBackend,
    policy: ExecutionPolicy,
    normalizer: DefaultPayloadNormalizer,
    resolver: DefaultMeshResolver,
}

impl AbfhExecutor {
    pub const fn new(decoder: AbfhDecoder) -> Self {
        Self {
            decoder,
            native: NativeBackend,
            wasm: WasmBackend,
            cloud: CloudBackend,
            policy: ExecutionPolicy {
                min_slot_class: HookAuthorityClass::A1Transform,
                require_parent_for_super: false,
                allow_dynamic_call: true,
            },
            normalizer: DefaultPayloadNormalizer {
                max_payload_bytes: 1024 * 1024,
            },
            resolver: DefaultMeshResolver,
        }
    }

    pub fn execute(
        &self,
        instr: &AbfhInstruction,
        decoded: DecodedFbiAddress,
    ) -> Result<Vec<u8>, AbfhExecuteError> {
        let runtime = self
            .decoder
            .runtime_hint(decoded)
            .map_err(AbfhExecuteError::Decode)?;

        let fan_call = if instr.hbi_policy.dynamic_allowed && instr.abi_opcode.0 == u16::MAX {
            FanCallKind::Dynamic
        } else {
            FanCallKind::Public
        };

        let req = HbiRequest {
            fbi32: Some((instr.fbi_id & 0xFFFF_FFFF) as u32),
            fbi64: Some(instr.fbi_id),
            hp_slot: None,
            fah_r: None,
            fah_c: None,
            astc_hash: None,
            rrp_hint: None,
            runtime,
            parent_runtime: Some(runtime),
            super_runtime: Some(runtime),
            fan_call,
            fan_name: "abfh.execute",
            payload: instr.payload.clone(),
            slot_class: to_slot_class(instr.hbi_policy.authority_level),
        };

        self.policy.enforce(&req)?;

        let ctx = self.normalizer.normalize(&req)?;
        let target = self.resolver.resolve(&req)?;

        let router = HbiRouter::new(&self.native, &self.wasm);
        let bridge_output = router.dispatch(target, &ctx)?;

        if bridge_output.is_empty() && matches!(target, rr_infra_hbi::ExecutionTarget::Pass) {
            // P0 pass-through routes to cloud backend stub.
            return self
                .cloud
                .run(&ctx.payload)
                .ok_or(AbfhExecuteError::Backend);
        }

        self.normalizer
            .map_result(bridge_output.as_slice())
            .map_err(AbfhExecuteError::from)
    }
}

fn to_slot_class(level: u8) -> HookAuthorityClass {
    match level {
        0 => HookAuthorityClass::A0Passive,
        1 => HookAuthorityClass::A1Transform,
        2 => HookAuthorityClass::A2Influence,
        _ => HookAuthorityClass::A3Critical,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::AbiOpCode;
    use hace_fem_fan_fbi::Fbi64;

    #[test]
    fn executes_nep_id_through_native_backend() {
        let decoder = AbfhDecoder::new();
        let executor = AbfhExecutor::new(decoder);

        let fbi = Fbi64::from_parts(0x4, 0x001, 0x01, 0x01, 0x00, 0x01).raw();
        let instr = AbfhInstruction::new(AbiOpCode(0x10), fbi, alloc::vec![1, 2, 3]);
        let decoded = decoder.decode(fbi).expect("decode");
        let out = executor.execute(&instr, decoded).expect("execute");
        assert_eq!(&out[..2], b"N:");
    }
}
