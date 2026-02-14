//! # Chitin - The JetCrab Core Engine
//!
//! Chitin library wraps a WebAssembly runtime (wasmtime) to execute JavaScript engines like QuickJS,
//! providing a lightweight, sandboxed, and portable execution environment.

pub mod engine;

pub use engine::{JetCrabEngine, EngineConfig, EngineStats};

// Re-export boa_engine for consumers if enabled
#[cfg(feature = "boa_engine")]
pub use boa_engine;

