# Chitin

> The robust, modular WASM-based engine for JetCrab.

## 📊 Status: **Architectural Preview (v0.4.0)**

| Component | Status | Notes |
| :--- | :--- | :--- |
| **Architecture** | ✅ **Complete** | Modular `bindings/`, Builder Config, `wasmtime` integration. |
| **CLI Integration** | ✅ **Complete** | `repl`, `run`, `eval` fully wired to `JetCrabRuntime`. |
| **Host Bindings** | ✅ **Implemented** | `fs`: read file, canonicalize (write to guest buffer). `net`: fetch HTTP(S), `_host_fetch_result(id, buf, cap)` for body. Prelude runs on first `evaluate()`. |
| **WASM Binary** | ❌ **Missing** | Requires `quickjs.wasm` (or equivalent) to execute JS. Without it, `evaluate()` returns placeholder. |
| **Memory Model** | 🚧 **Partial** | Host writes to guest memory (buf_ptr, buf_cap) for fs and fetch result. |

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

## Compliance & Standards

Chitin is built on a "Dual-Standard" architecture:

1.  **Host Compliance (WebAssembly Core)**:
    *   Powered by `wasmtime` (v22.0).
    *   Fully compliant with the **W3C WebAssembly Core Specification**.
    *   Supports **WASI** (WebAssembly System Interface) for secure system access.

2.  **Guest Compliance (ECMAScript/JavaScript)**:
    *   Compliance depends on the loaded WASM engine (e.g., QuickJS, SpiderMonkey).
    *   **Goal**: 100% **ECMA-262 (ES2025)** compliance.
    *   **Strategy**: Chitin injects a `prelude.js` polyfill at startup to add bleeding-edge features (like `Set.prototype.union`) that the raw engine might lack.

    *   **Strategy**: Chitin injects a `prelude.js` polyfill at startup to add bleeding-edge features (like `Set.prototype.union`) that the raw engine might lack.

## Feature Support

| Category | Status | Provider | Examples |
| :--- | :--- | :--- | :--- |
| **Syntax** | ✅ 100% | WASM Engine | `async/await`, `class`, `let/const`, `?.` |
| **Standard Lib** | ✅ 100% | WASM Engine | `Map`, `Set`, `Promise`, `JSON`, `Math` |
| **ESNext** | 🚧 90% | Chitin Polyfill | `Set.union`, `Temporal` (planned), `Decorators` |
| **System I/O** | 🚧 Partial | Chitin Host | `fs.read` (mapped), `console.log` (mapped) |
| **Browser APIs** | ❌ N/A | N/A | `window`, `document`, `DOM` (This is a Server Runtime) |

## Building

To build the library:

```bash
cargo build --release
```

## Host binding ABI (for WASM guests)

Guests that link against Chitin's `env` module can use:

- **`_host_fs_read(path_ptr, path_len, buf_ptr, buf_cap) -> i32`**  
  Reads file at path from guest memory. Writes file content into guest buffer at `buf_ptr` (max `buf_cap` bytes). Returns bytes written, or `-1` on error.

- **`_host_fs_canonicalize(path_ptr, path_len, buf_ptr, buf_cap) -> i32`**  
  Canonicalizes path. Writes result path (UTF-8) into buffer at `buf_ptr`. Returns bytes written, or `-1` on error.

- **`_host_fetch(url_ptr, url_len, opt_ptr, opt_len) -> i32`**  
  Performs HTTP(S) GET. Returns a fetch id (non-negative). Use `_host_fetch_result` to retrieve the body.

- **`_host_fetch_result(id, buf_ptr, buf_cap) -> i32`**  
  Copies the response body for fetch `id` into buffer at `buf_ptr`. Returns bytes written, or `-1` if id is invalid or buffer too small.

## License

This project is licensed under the MIT License.
