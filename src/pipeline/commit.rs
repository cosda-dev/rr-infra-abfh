use alloc::vec::Vec;

use super::AbfhCycleResult;

#[inline]
pub fn commit(output: Vec<u8>) -> Option<AbfhCycleResult> {
    if output.is_empty() {
        return None;
    }
    Some(AbfhCycleResult { output })
}
