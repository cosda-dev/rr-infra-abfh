extern crate alloc;

use alloc::vec::Vec;

use crate::runtime::RuntimeBackend;

#[derive(Clone, Copy, Debug)]
pub struct CloudBackend;

impl RuntimeBackend for CloudBackend {
    fn run(&self, payload: &[u8]) -> Option<Vec<u8>> {
        let mut out = Vec::with_capacity(payload.len() + 2);
        out.extend_from_slice(b"C:");
        out.extend_from_slice(payload);
        Some(out)
    }
}
