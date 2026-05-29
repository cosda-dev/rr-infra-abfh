#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod core;
pub mod isa;
pub mod pipeline;
pub mod runtime;
pub mod scheduler;

pub use core::{
    AbfhCpu, AbfhDecodeError, AbfhDecoder, AbfhExecuteError, AbfhExecutor, AbfhInstruction,
    AbiOpCode, HbiExecutionPolicy,
};
pub use pipeline::{run_cycle, AbfhCycleResult};
pub use scheduler::AbfhScheduler;

#[cfg(test)]
mod tests;
