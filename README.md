# Chitin

Chitin is the core execution engine for the JetCrab Runtime. It is designed as a lightweight, embeddable library that wraps a WebAssembly (WASM) runtime to execute JavaScript code.

## Overview

Unlike traditional JavaScript runtimes that bind directly to C++ engines like V8 or JavaScriptCore, Chitin leverages `wasmtime` to run a JavaScript engine (such as QuickJS) compiled to WASM. This architecture provides several key benefits:

*   **Sandboxing**: JavaScript code executes within a secure WASM sandbox, isolating it from the host system.
*   **Portability**: The engine runs anywhere `wasmtime` is supported, without requiring complex build chains or platform-specific linkers.
*   **Modularity**: The underlying JavaScript engine can be swapped by changing the WASM binary.

## Architecture

Chitin exposes a high-level API for initializing the engine, managing configuration, and executing code.

*   **JetCrabEngine**: The main entry point. It manages the WASM `Store`, `Linker`, and `Module`.
*   **EngineConfig**: Configuration options for memory limits, execution time, and available features.

## Usage

Add `chitin` to your `Cargo.toml`:

```toml
[dependencies]
chitin = { path = "path/to/chitin" }
```

Initialize and use the engine:

```rust
use chitin::{JetCrabEngine, EngineConfig};

fn main() -> Result<(), String> {
    let mut engine = JetCrabEngine::new();
    
    // Initialize the engine (loads the WASM module)
    engine.init()?;
    
    // Evaluate JavaScript code
    let result = engine.evaluate("2 + 2")?;
    println!("Result: {}", result);
    
    Ok(())
}
```

## Building

To build the library:

```bash
cargo build --release
```

## License

This project is licensed under the MIT License.
