use wasmtime::{Linker, Caller};
use crate::engine::EngineState;
use tracing::{info, error};

pub fn register(linker: &mut Linker<EngineState>) -> anyhow::Result<()> {
    // _host_fs_read(path_ptr, path_len, out_ptr_ptr, out_len_ptr) -> i32 (0=ok, 1=err)
    linker.func_wrap("env", "_host_fs_read", |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, _out_ptr_ptr: i32, _out_len_ptr: i32| -> i32 {
         // 1. Read path from WASM memory
         let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return 1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        
        let path_bytes = match mem_slice.get(path_ptr as usize..(path_ptr + path_len) as usize) {
            Some(b) => b,
            None => return 1,
        };
        let path_str = String::from_utf8_lossy(path_bytes).to_string();

        // 2. Read file from Host (Sandboxed check TODO)
        match std::fs::read(&path_str) {
            Ok(_) => {
                info!("[WASM FS] Read requested for: {}", path_str);
                // In real impl, write to output ptr
                1 // Return implementation pending
            },
            Err(_) => 1, 
        }
    })?;

    // _host_fs_canonicalize
    linker.func_wrap("env", "_host_fs_canonicalize", |mut caller: Caller<'_, EngineState>, path_ptr: i32, path_len: i32, _out_ptr_ptr: i32, _out_len_ptr: i32| -> i32 {
        let mem = match caller.get_export("memory") {
            Some(wasmtime::Extern::Memory(mem)) => mem,
            _ => return 1,
        };
        let (mem_slice, _store) = mem.data_and_store_mut(&mut caller);
        
        let path_bytes = match mem_slice.get(path_ptr as usize..(path_ptr + path_len) as usize) {
            Some(b) => b,
            None => return 1,
        };
        let path_str = String::from_utf8_lossy(path_bytes).to_string();

        info!("[WASM FS] Canonicalize requested for: {}", path_str);
        1
    })?;

    Ok(())
}
