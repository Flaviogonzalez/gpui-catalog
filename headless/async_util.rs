// Copied from gpui-base 1.1.0 (Apache-2.0, https://github.com/longbridge/gpui-kit) and trimmed.
#![allow(clippy::all)]

//! Cross-platform async channel primitives for native and WASM targets.

pub use smol::channel::{Receiver, Sender, unbounded};
