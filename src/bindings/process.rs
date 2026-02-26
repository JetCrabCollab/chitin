use wasmtime::{Linker, Caller};
use crate::engine::EngineState;
use tracing::{info, debug};
use std::env;

pub fn register(linker: &mut Linker<EngineState>) -> anyhow::Result<()> {
    // _host_process_get_env(name_ptr, name_len, out_ptr_ptr, out_len_ptr) -> i32 (0=found, 1=not found)
    linker.func_wrap("env", "_host_process_get_env", |mut caller: Caller<'_, EngineState>, name_ptr: i32, name_len: i32, _out_ptr_ptr: i32, _out_len_ptr: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return 1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        
        let name_bytes = match mem_slice.get(name_ptr as usize..(name_ptr + name_len) as usize) {
            Some(b) => b,
            None => return 1,
        };
        let name = String::from_utf8_lossy(name_bytes).to_string();

        match env::var(&name) {
            Ok(val) => {
                debug!("[WASM PROCESS] Env var '{}' found: {}", name, val);
                // Implementation pending: Write 'val' to WASM memory
                // Requires malloc or pre-allocated buffer strategy
                0 
            },
            Err(_) => {
                debug!("[WASM PROCESS] Env var '{}' not found", name);
                1
            }
        }
    })?;

    // _host_process_get_args() -> i32 (count)
    // Implementation would require passing array of strings. 
    // For now, simpler binding to get single arg by index?
    // Let's stick to env for now as Proof of Concept for this file.
    
    Ok(())
}
