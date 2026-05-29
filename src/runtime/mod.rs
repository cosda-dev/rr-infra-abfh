mod cloud_backend;
mod native_backend;
mod wasm_backend;

pub use cloud_backend::CloudBackend;
pub use native_backend::NativeBackend;
pub use wasm_backend::WasmBackend;

pub trait RuntimeBackend {
    fn run(&self, payload: &[u8]) -> Option<alloc::vec::Vec<u8>>;
}
