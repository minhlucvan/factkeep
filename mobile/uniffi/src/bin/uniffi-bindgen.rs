//! Generates Swift and Kotlin bindings from the built library (UniFFI library mode).
//!
//! Usage: cargo run --features cli --bin uniffi-bindgen -- generate \
//!          --library target/release/libfactkeep_mobile_uniffi.dylib \
//!          --language swift --out-dir generated/swift
fn main() {
    uniffi::uniffi_bindgen_main();
}
