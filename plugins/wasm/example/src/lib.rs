// SPDX-License-Identifier: MIT OR Apache-2.0
//!
//! Reference WASM plugin (rung 3) for TPT Cambium.
//!
//! Build for the capability-sandboxed host:
//!
//! ```sh
//! rustup target add wasm32-unknown-unknown
//! cargo build --target wasm32-unknown-unknown --release \
//!   -p cambium-wasm-example \
//!   --manifest-path plugins/wasm/example/Cargo.toml
//! # The produced .wasm is loaded by the extension engine's wasm rung.
//! ```
//!
//! The host (`tpt-cambium-ext`, `author::apply_wasm`) links the `cambium_*`
//! host functions and provides no WASI, so this module is fully sandboxed: it
//! can only call back into the granted host actions. String arguments are passed
//! by pointer+length into this module's own linear memory, which the host reads.

#![no_std]

#[no_mangle]
pub extern "C" fn run() {
    let msg = "sun-load-shed active: 40% load shed";
    unsafe {
        cambium_emit_beacon(msg.as_ptr() as i32, msg.len() as i32);
        cambium_set_load_shed(0.4);
    }
}

extern "C" {
    fn cambium_propose(title_ptr: i32, title_len: i32, body_ptr: i32, body_len: i32) -> i32;
    fn cambium_ingest(organ_ptr: i32, organ_len: i32, payload_ptr: i32, payload_len: i32) -> i32;
    fn cambium_set_load_shed(frac: f32) -> i32;
    fn cambium_emit_beacon(ptr: i32, len: i32) -> i32;
    fn cambium_http(url_ptr: i32, url_len: i32, body_ptr: i32, body_len: i32) -> i32;
}

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
