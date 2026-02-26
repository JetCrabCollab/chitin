# Obtaining quickjs.wasm

Chitin requires a WebAssembly module that exports the [Guest ABI](../README.md#guest-abi-expected-from-wasm-module) to execute JavaScript.

## Option 1: Use the test stub

For testing without a full JS engine:

```bash
cd chitin
wat2wasm tests/fixtures/quickjs_stub.wat -o quickjs_stub.wasm
```

Set `EngineConfig::wasm_binary_path` to `quickjs_stub.wasm`. This stub echoes input as output and does not execute real JS.

## Option 2: Build QuickJS to WASM

1. Clone [QuickJS](https://bellard.org/quickjs/) or a fork that supports WASM.
2. Use [wasi-sdk](https://github.com/WebAssembly/wasi-sdk) or [emscripten](https://emscripten.org/) to compile QuickJS to WASM.
3. Ensure the binary exports: `memory`, `eval`, `get_result`.
4. Link against Chitin's host ABI (import `_host_fs_read`, `_host_fetch`, etc. from `env`).

## Option 3: Pre-built binaries

Pre-built `quickjs.wasm` may be available from the JetCrab releases. Check [releases](https://github.com/JetCrabCollab/chitin/releases).

## Host ABI Reference

See [Chitin README](../README.md#host-binding-abi-for-wasm-guests) for the full list of host functions.
