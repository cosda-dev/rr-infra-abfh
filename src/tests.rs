extern crate alloc;

use alloc::vec;

use crate::core::{AbfhCpu, AbfhDecoder, AbfhExecutor, AbfhInstruction, AbiOpCode};
use crate::isa::fbi_layer::encode_fbi64;
use crate::pipeline::run_cycle;

#[test]
fn abfh_nep_instruction_routes_to_native() {
    let decoder = AbfhDecoder::new();
    let executor = AbfhExecutor::new(decoder);
    let cpu = AbfhCpu::new(decoder, executor);

    let fbi = encode_fbi64(0x4, 0x001, 0x01, 0x01, 0x00, 0x01).raw();
    let instr = AbfhInstruction::new(AbiOpCode(0x11), fbi, vec![7, 8]);

    let out = cpu.execute(&instr).expect("execute");
    assert_eq!(&out[..2], b"N:");
}

#[test]
fn abfh_cep_instruction_routes_to_wasm() {
    let decoder = AbfhDecoder::new();
    let executor = AbfhExecutor::new(decoder);
    let cpu = AbfhCpu::new(decoder, executor);

    let fbi = encode_fbi64(0x5, 0x001, 0x03, 0x01, 0x00, 0x01).raw();
    let instr = AbfhInstruction::new(AbiOpCode(0x22), fbi, vec![1, 2, 3]);

    let out = cpu.execute(&instr).expect("execute");
    assert_eq!(&out[..2], b"W:");
}

#[test]
fn abfh_pipeline_cycle_runs() {
    let decoder = AbfhDecoder::new();
    let executor = AbfhExecutor::new(decoder);
    let cpu = AbfhCpu::new(decoder, executor);

    let fbi = encode_fbi64(0x4, 0x001, 0x02, 0x01, 0x00, 0x01).raw();
    let instr = AbfhInstruction::new(AbiOpCode(0x30), fbi, vec![9]);

    let result = run_cycle(&cpu, &instr).expect("cycle");
    assert_eq!(&result.output[..2], b"N:");
}
