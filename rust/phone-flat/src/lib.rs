//! The bytes that cross between Rust and Kotlin, as `flatc` writes the code for them from `bridge.fbs`.
//!
//! It's a crate of its own because the generated code is full of `unsafe`. Nothing else may be in here but the memory in which
//! it writes, which can't do without, either. Only `phone-bytes`
//! uses it: the layout can still be exchanged for another one, and then nobody else notices.

#[rustfmt::skip]
#[allow(clippy::all, mismatched_lifetime_syntaxes, unsafe_op_in_unsafe_fn, unused)]
#[path = "generated/bridge_generated.rs"]
mod generated;
mod memory;

pub use flatbuffers;
pub use generated::io::cortexkit::alfonso::bridge::flat::*;
pub use memory::Memory;
